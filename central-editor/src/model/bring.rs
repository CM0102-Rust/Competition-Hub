//! A part of the rules of a competition brought to another one that is there already: who enters, the stages, the calendar or the rules of the
//! matches. What it says of the competitions of its country becomes the ones of the other: the first division, the second, the main cup.

use super::project::Project;
use super::tree::cited;
use super::wizard::other_comps;
use super::years::in_year;
use crate::hub::json::Json;
use crate::hub::lang::{pick, Lang};
use crate::hub::validate::has_source;
use std::collections::BTreeMap;

/// The tabs a part comes from, with the members of each.
pub const PARTS: [(&str, &[&str]); 4] = [("entrants", &["entrants"]), ("stages", &["stages", "constructor.stages"]), ("calendar", &["calendar", "dates", "generator"]), ("rules", &["rules"])];

/// What of the rules is of a competition alone: its neighbours, and whether its clubs are of one nation.
const ITS_OWN: [&str; 3] = ["rules.league_above", "rules.league_below", "rules.club_type"];

fn members(part: &str) -> &'static [&'static str] {
    PARTS.iter().find(|p| p.0 == part).map_or(&[], |p| p.1)
}

/// Whether the part of a competition may go to another: both are of a country or both between countries, and of one kind (a cup with groups is a cup).
pub fn fits(p: &Project, part: &str, from: &str, to: &str) -> bool {
    let (Some(a), Some(b)) = (p.file(from), p.file(to)) else { return false };
    let kind = |f: &Json| f.at("class.type").str().map(|t| if t == "group_cup" { "cup" } else { t }.to_string());
    from != to && members(part).first().is_some_and(|m| a.at(m).arr().len() + a.at(m).members().len() > 0)
        && a.at("identity.nation").is_null() == b.at("identity.nation").is_null() && kind(a) == kind(b)
}

/// The divisions of a country from the top, as the ladder of the first one says, or each one the league below of the other.
fn divisions(p: &Project, nation: &Json) -> Vec<String> {
    let Some(top) = nation.at("roles.top_league").str() else { return Vec::new() };
    let ladder: Vec<String> = p.file(top).map_or(Vec::new(), |f| f.at("turnover.ladder").arr().iter().map(|x| x.str().unwrap_or("").to_string()).collect());
    if ladder.len() > 1 {
        return ladder;
    }
    let below = |k: &String| cited(p.file(k)?.at("rules.league_below")).map(str::to_string);
    std::iter::successors(Some(top.to_string()), below).take(12).collect()
}

/// Each competition of the country of `from`, and the one in its place in the country of `to`; `None` where that has none.
fn places(p: &Project, from: &str, to: &str) -> BTreeMap<String, Option<String>> {
    let of = |k: &str| p.file(k).and_then(|f| f.at("identity.nation").str()).unwrap_or("").to_string();
    let (a, b) = (of(from), of(to));
    let mut out = BTreeMap::new();
    if a != b {
        out.extend(p.files().filter(|(_, f)| f.at("identity.nation").str() == Some(a.as_str())).map(|(k, _)| (k.clone(), None)));
        if let (Some(x), Some(y)) = (p.file(&format!("nation:{a}")), p.file(&format!("nation:{b}"))) {
            out.extend(divisions(p, x).into_iter().zip(divisions(p, y)).filter(|(x, y)| !x.is_empty() && !y.is_empty()).map(|(x, y)| (x, Some(y))));
            for (role, id) in x.get("roles").members() {
                if let (Some(id), Some(other)) = (id.str(), y.at(&format!("roles.{role}")).str()) {
                    out.insert(id.to_string(), Some(other.to_string()));
                }
            }
        }
        out.insert(a, Some(b));
    }
    out.insert(from.to_string(), Some(to.to_string()));
    out
}

/// The file of `to` with a part of the one of `from`, as it is in the season of `year`; and how many of its lines stayed out, for speaking of a
/// competition or of clubs that the country of `to` does not have.
pub fn bring(p: &Project, part: &str, from: &str, to: &str, year: i32, lang: Lang) -> Result<(Json, usize), String> {
    let (Some(source), Some(file)) = (p.file(from), p.file(to)) else { return Err(from.to_string()) };
    let (source, map, mut out) = (in_year(source, year), places(p, from, to), file.clone());
    let abroad = source.at("identity.nation") != file.at("identity.nation");
    let mut left = 0;
    for m in members(part) {
        let v = source.at(m);
        if v.is_null() {
            out.remove(m);
            continue;
        }
        if let ("entrants", Json::Arr(lines)) = (*m, v) {
            // (a line that speaks of what the other country does not have would let in others, or nobody)
            let whole = |x: &Json| other_comps(x, &map).filter(|new| same_shape(x, new) && has_source(new) && !(abroad && of_a_database(x)));
            let new: Vec<Json> = lines.iter().filter_map(whole).collect();
            left = lines.len() - new.len();
            if new.is_empty() {
                return Err(pick(lang, "Nothing was brought: no line of who enters there has a counterpart in this country", "Nada foi trazido: nenhuma linha de quem entra lá tem correspondente neste país").to_string());
            }
            out.set(m, new);
        } else if let Some(new) = other_comps(v, &map) {
            out.set(m, new);
        }
    }
    if part == "rules" {
        for m in ITS_OWN {
            match file.at(m) {
                Json::Null if !file.at("rules").has(&m[6..]) => _ = out.remove(m),
                own => _ = out.set(m, own.clone()),
            }
        }
    }
    // the changes by year of this one would go over what came
    let of_part = |k: &str| members(part).iter().any(|m| m.split('.').next() == Some(k) && *m != "constructor.stages");
    if let Some(all) = out.at_mut("variants").and_then(Json::arr_mut) {
        for v in all.iter_mut() {
            let gone: Vec<String> = v.members().iter().map(|x| x.0.clone()).filter(|k| of_part(k)).collect();
            gone.iter().for_each(|k| _ = v.remove(k));
        }
        all.retain(|v| v.members().iter().any(|(k, _)| !["from", "until", "when", "if_year", "unless_year"].contains(&k.as_str())));
    }
    if out.get("variants").arr().is_empty() {
        out.remove("variants");
    }
    Ok((out, left))
}

/// Whether a line cites by its name something of the database, a club or a division without a file: it is of its country.
fn of_a_database(v: &Json) -> bool {
    !v.get("clubs").is_null() || v.has("db") || v.arr().iter().any(of_a_database) || v.members().iter().any(|(_, x)| of_a_database(x))
}

/// Whether nothing went away when the ids changed.
fn same_shape(a: &Json, b: &Json) -> bool {
    match (a, b) {
        (Json::Arr(x), Json::Arr(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_shape(x, y)),
        (Json::Obj(x), Json::Obj(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_shape(&x.1, &y.1)),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::super::project::tests::Folder;
    use super::super::wizard::tests::with_database;
    use super::super::wizard::{self, NewNation};
    use super::*;

    /// The Charity Shield's clubs in a super cup of Austria, and the stages and the rules of a cup in another.
    #[test]
    fn a_part_of_the_rules_goes_to_another() {
        let folder = Folder::new("bring");
        let mut p = with_database(&folder);
        let files = wizard::nation(&p, &NewNation::propose(&p, 2, 2001), 2001, Lang::En).unwrap();
        p.change(files.into_iter().map(|(k, f)| (k, Some(f))).collect(), None, "");
        let n = wizard::NewCompetition { from: "por_super".into(), nation: Some("aut".into()), confederation: None, comp: None, name: "Super Cup".into(), short: String::new(), abbreviation: String::new(), reputation: None };
        let from = p.files().find(|(k, f)| f.at("class.type").str() == Some("super_cup") && k.starts_with("por_")).map(|x| x.0.clone()).unwrap();
        let new = wizard::competition(&p, &wizard::NewCompetition { from, ..n }, 2001, Lang::En).unwrap();
        let id = new[0].0.clone();
        p.change(new.into_iter().map(|(k, f)| (k, Some(f))).collect(), None, "");
        let text = |v: &Json| v.text().split_whitespace().collect::<String>();
        assert!(fits(&p, "entrants", "eng_charity", &id) && !fits(&p, "entrants", "eng_prm", &id) && !fits(&p, "entrants", "uefa_super_cup", &id));
        let (file, left) = bring(&p, "entrants", "eng_charity", &id, 2001, Lang::En).unwrap();
        assert_eq!((text(file.get("entrants")).as_str(), left), (r#"[{"from":"aut_first","winner":true},{"from":"aut_cup","winner":true},{"if_same_club":{"from":"aut_first","runner_up":true}}]"#, 0));
        assert_eq!((file.get("identity"), file.get("stages")), (p.file(&id).unwrap().get("identity"), p.file(&id).unwrap().get("stages")), "the rest is its own");
        // the second division is the second one; the third, which Austria does not have here, stays out with its line
        let mut cup = p.file("eng_fa_cup").unwrap().clone();
        cup.set("entrants", Json::parse(r#"[{"from": "eng_prm", "positions": "1..4", "round": 3}, {"from": ["eng_first"], "round": 2}, {"from": "eng_second"}, {"from": [{"db": "English Northern Premier"}]}, {"from": {"nation": "eng"}, "fill_to": 8}]"#).unwrap());
        p.change(vec![("eng_fa_cup".into(), Some(cup))], None, "");
        let (file, left) = bring(&p, "entrants", "eng_fa_cup", "aut_cup", 2001, Lang::En).unwrap();
        assert_eq!((text(file.get("entrants")).as_str(), left), (r#"[{"from":"aut_first","positions":"1..4","round":3},{"from":["aut_second"],"round":2},{"from":{"nation":"aut"},"fill_to":8}]"#, 2));
        // the calendar of a league, and its rules without its neighbours
        let (file, _) = bring(&p, "calendar", "eng_prm", "aut_first", 2001, Lang::En).unwrap();
        assert_eq!(file.get("calendar"), p.file("eng_prm").unwrap().get("calendar"));
        let (file, _) = bring(&p, "rules", "eng_prm", "aut_first", 2001, Lang::En).unwrap();
        assert_eq!((file.at("rules.legs"), file.at("rules.league_below")), (p.file("eng_prm").unwrap().at("rules.legs"), p.file("aut_first").unwrap().at("rules.league_below")));
    }
}
