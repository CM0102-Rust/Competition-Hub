//! The new countries whose divisions ask for more clubs than the database has. The game plays a division whole or not at all, and
//! does not offer a country without its first one (`hub::mend::without_clubs`): here it is told before, and set right.

use super::country::{comps_of, first_season};
use super::dates::{stage_dates, table_dates};
use super::project::{clubs, Edit, Project};
use super::years::in_year;
use crate::hub::json::Json;
use crate::hub::lang::{pick, Lang};
use crate::hub::mend::without_clubs;
use crate::hub::pack::{names, original, tables};
use crate::hub::rounds::shorter;
use crate::hub::sides::Side;
use crate::hub::teams::second_teams;

/// The fewest clubs a division is made of when it is set right: with less than these it is turned off.
pub const FEWEST: i64 = 4;

/// A country with a division the game will not play in this database.
#[derive(Clone, Debug, PartialEq)]
pub struct Lack {
    pub nation: String,
    pub name: String,
    /// The clubs the database has of it, the second teams left out.
    pub clubs: i64,
    /// Its divisions from the top: the file, the name, the clubs it takes and whether it goes without.
    pub divisions: Vec<(String, String, i64, bool)>,
}

impl Lack {
    /// Whether the game does not offer the country at all.
    pub fn whole(&self) -> bool {
        self.divisions.first().is_some_and(|d| d.3)
    }

    pub fn said(&self, lang: Lang) -> String {
        let asked = self.divisions.iter().map(|d| format!("{} ({})", d.1, d.2)).collect::<Vec<_>>().join(", ");
        let out = self.divisions.iter().filter(|d| d.3).map(|d| d.1.as_str()).collect::<Vec<_>>().join(", ");
        let (name, n) = (&self.name, self.clubs);
        match (lang, self.whole()) {
            (Lang::En, true) => format!("{name}: your database has {n} clubs, and the divisions ask for {asked}. The game will not offer this country: its first division has to be complete."),
            (Lang::Pt, true) => format!("{name}: a sua base tem {n} clubes, e as divisões pedem {asked}. O jogo não vai oferecer este país: a primeira divisão precisa estar completa."),
            (Lang::En, false) => format!("{name}: your database has {n} clubs, and the divisions ask for {asked}. The game only plays complete divisions: these stay out: {out}."),
            (Lang::Pt, false) => format!("{name}: a sua base tem {n} clubes, e as divisões pedem {asked}. O jogo só joga divisões completas: ficam de fora: {out}."),
        }
    }

    /// What a person may do about it, after the button.
    pub fn or_else(&self, lang: Lang) -> &'static str {
        match self.whole() && self.clubs < FEWEST {
            true => pick(lang, "There are too few clubs for a division: create them in the database, with this country.", "Há poucos clubes para uma divisão: crie os que faltam na base, com este país."),
            false => pick(lang, "Or create the missing clubs in the database, with this country.", "Ou crie na base os clubes que faltam, com este país."),
        }
    }
}

/// What a new country lacks; `None` for one of the game's own, and for one that has all.
pub fn lack(p: &Project, nation: &str) -> Option<Lack> {
    let (db, file) = (p.db.as_ref()?, p.file(nation)?);
    if original(nation).is_some() || file.get("playable").bool() != Some(true) {
        return None;
    }
    let (row, year) = (p.nation_id(nation)?, first_season(p));
    let own: Vec<_> = clubs(db).filter(|c| c.nation == row).map(|c| (c.id as usize, c.name.clone(), c.short.clone())).collect();
    let here = (own.len() - second_teams(&own).len()) as i64;
    let leagues: Vec<(String, i64)> = comps_of(p, nation).into_iter().filter(|k| !p.off().contains(k)).filter_map(|k| {
        let f = in_year(p.file(&k)?, year);
        let division = f.at("class.type").str() == Some("league") && f.at("table.club_field").str() != Some("reserve_division") || f.at("table.division").str() == Some(&k);
        let takes = f.at("table.clubs").int().filter(|_| division)? * tables(&f);
        Some((k, takes))
    }).collect();
    let without = without_clubs(&leagues.iter().map(|l| l.1).collect::<Vec<_>>(), here);
    without.contains(&true).then(|| Lack {
        nation: nation.to_string(),
        name: names(file).find_map(|n| db.nation(n)).map_or_else(|| p.name(nation), |n| db.shown_nation(n, p.lang).to_string()),
        clubs: here,
        divisions: leagues.into_iter().zip(without).map(|((k, takes), out)| (k.clone(), p.name(&k), takes, out)).collect(),
    })
}

/// The countries of the project that lack clubs.
pub fn lacking(p: &Project) -> Vec<Lack> {
    let nations: Vec<String> = p.files().map(|f| f.0).filter(|k| k.starts_with("nation:")).cloned().collect();
    nations.iter().filter_map(|k| lack(p, k)).collect()
}

/// A knockout with a side for a place its table no longer has, for so many `clubs`: the best ones play the rounds they are enough for,
/// as the game does (`hub::rounds::shorter`). `None` for one that is as it was, or that does not list its seeds.
fn shorter_stage(stage: &Json, clubs: i64) -> Option<Json> {
    let (sides, seeds) = (stage.get("sides").arr(), stage.get("seeds").arr());
    let seeds: Vec<u8> = seeds.iter().filter_map(|s| s.int().map(|n| n as u8)).collect();
    let places: Vec<usize> = sides.iter().filter_map(|s| Side::read(s.str()?).filter(|s| s.of.is_none()).map(|s| s.nth)).collect();
    if seeds.is_empty() || sides.len() != seeds.len() || places.len() != sides.len() || places.iter().all(|n| *n as i64 <= clubs) {
        return None;
    }
    let order = shorter(&seeds, clubs as usize, 1);
    let rounds = stage.get("rounds").arr();
    let played = order.len().checked_ilog2()? as usize;
    if order.len() < 2 || played > rounds.len() {
        return None;
    }
    let mut new = stage.clone();
    let side = |seed: &u8| seeds.iter().position(|s| s == seed).map(|k| sides[k].clone());
    new.set("sides", order.iter().filter_map(side).collect::<Vec<_>>());
    new.set("seeds", order.iter().map(|n| Json::from(*n as i64)).collect::<Vec<_>>());
    let mut left: Vec<Json> = rounds[rounds.len() - played..].to_vec();
    left[0].set("teams", [order.len() as i64, order.len() as i64 / 2, order.len() as i64, 0].map(Json::from).to_vec());
    new.set("rounds", left);
    Some(new)
}

/// Gives each division of a country the clubs the database has for it, from the top down, and turns off the ones left with too few. It
/// is one step to undo for each division. False when there are not even the clubs of a first one.
pub fn set_right(p: &mut Project, nation: &str, lang: Lang) -> bool {
    let Some(lack) = lack(p, nation).filter(|l| l.clubs >= FEWEST) else { return false };
    let (year, own) = (first_season(p), p.file(nation).cloned().unwrap_or(Json::Null));
    let mut left = lack.clubs;
    for (key, _, takes, without) in &lack.divisions {
        if !without {
            left -= takes;
            continue;
        }
        let parts = p.file(key).map_or(1, |f| tables(&in_year(f, year))).max(1);
        let each = left / parts;
        if each < FEWEST {
            p.turn(key, false);
            continue;
        }
        left -= each * parts;
        p.edit(key, &[Edit { path: "table.clubs".into(), value: Some(each.into()) }]);
        let Some(file) = p.file(key).cloned() else { continue };
        let stages: Vec<Edit> = file.get("stages").arr().iter().enumerate().filter_map(|(k, s)| Some(Edit { path: format!("stages.{k}"), value: Some(shorter_stage(s, each)?) })).collect();
        p.edit(key, &stages);
        // the days for these clubs, where the file writes them; the game makes its own when they do not serve
        for dates in [|f: &Json, n: &Json, y: i32, l: Lang| table_dates(f, n, y, l).map(|d| d.0), stage_dates] {
            let edits = p.file(key).and_then(|f| dates(f, &own, year, lang).ok()).unwrap_or_default();
            p.edit(key, &edits);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::project::tests::Folder;
    use super::super::wizard::tests::with_database;
    use super::super::wizard::{self, NewNation};
    use super::*;
    use crate::hub::validate::Level;

    /// Austria, with forty clubs, asked for more: a second division short, one with nobody, and a country without a first one.
    #[test]
    fn a_country_without_clubs() {
        let folder = Folder::new("complete");
        let made = |sizes: [i64; 3]| {
            let mut p = with_database(&folder);
            let mut n = NewNation::propose(&p, 2, 2001);
            n.rules = "nation:por".to_string();
            n.resize(&p, 3);
            n.by_reputation(&p, 12);
            let files = wizard::nation(&p, &n, 2001, Lang::En).unwrap();
            let nation = files.iter().find(|f| f.0.starts_with("nation:")).unwrap().0.clone();
            p.change(files.into_iter().map(|(k, f)| (k, Some(f))).collect(), None, "");
            let leagues: Vec<String> = comps_of(&p, &nation).into_iter().filter(|k| p.file(k).unwrap().at("class.type").str() == Some("league")).collect();
            leagues.iter().zip(sizes).for_each(|(k, n)| _ = p.edit(k, &[Edit { path: "table.clubs".into(), value: Some(n.into()) }]));
            (p, nation, leagues)
        };
        let clubs = |p: &Project, k: &str| p.file(k).unwrap().at("table.clubs").int();
        let (p, nation, _) = made([14, 14, 12]);
        assert_eq!((lack(&p, &nation), lacking(&p)), (None, vec![]));
        let (mut p, nation, leagues) = made([18, 18, 16]);
        let l = lack(&p, &nation).unwrap();
        assert_eq!((l.clubs, l.whole(), l.divisions.iter().map(|d| d.3).collect::<Vec<_>>()), (40, false, vec![false, false, true]));
        assert!(l.said(Lang::Pt).contains("40 clubes") && set_right(&mut p, &nation, Lang::En));
        assert_eq!((clubs(&p, &leagues[2]), p.off().is_empty(), lack(&p, &nation)), (Some(4), true, None));
        let (mut p, nation, leagues) = made([20, 19, 16]);
        assert!(set_right(&mut p, &nation, Lang::En) && p.off().contains(&leagues[2]) && lack(&p, &nation).is_none());
        let (mut p, nation, leagues) = made([44, 18, 16]);
        assert!(lack(&p, &nation).unwrap().whole() && set_right(&mut p, &nation, Lang::En));
        assert_eq!((clubs(&p, &leagues[0]), lack(&p, &nation)), (Some(40), None));
        // the days are the ones of the clubs left
        let (mut p, nation, leagues) = made([12, 18, 16]);
        assert!(set_right(&mut p, &nation, Lang::En) && clubs(&p, &leagues[2]) == Some(10));
        let wrong: Vec<String> = p.findings(Lang::En).into_iter().filter(|f| f.level == Level::Error && f.file == leagues[2]).map(|f| format!("{}: {}", f.path, f.message)).collect();
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(p.file(&leagues[2]).unwrap().at("calendar.rounds").arr().len(), 18);
    }

    #[test]
    fn a_knockout_of_a_smaller_table() {
        let stage = Json::parse(r#"{"type": "knockout", "sides": ["table:8", "table:1", "table:5", "table:4", "table:7", "table:2", "table:6", "table:3"], "seeds": [8, 1, 5, 4, 7, 2, 6, 3],
            "rounds": [{"name": 120, "teams": [8, 4, 8, 0]}, {"name": 130, "teams": [4, 2, 0, 0]}, {"name": 150, "teams": [2, 1, 0, 0]}]}"#).unwrap();
        assert_eq!(shorter_stage(&stage, 8), None);
        let new = shorter_stage(&stage, 5).unwrap();
        assert_eq!(new.get("sides").text(), Json::parse(r#"["table:4", "table:1", "table:3", "table:2"]"#).unwrap().text());
        assert_eq!((new.get("rounds").arr().len(), new.at("rounds.0.name").int(), new.at("rounds.0.teams").text()), (2, Some(130), Json::parse("[4, 2, 4, 0]").unwrap().text()));
    }
}
