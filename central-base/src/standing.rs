//! The reputation of a competition the database has none of (docs/COMPETITION_FILES.md, section 3.9): the game asks it
//! of every competition, and a file need not say it. A league has the one that leagues with clubs as strong as its own have in
//! the database in hand, and a cup of a country the one of its first division less two.
use crate::database::{folded, Club, Comp, Database};
use crate::json::Json;
use crate::menu::texts;
use crate::pack::{names, original};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::RangeInclusive;

/// The reputations of a competition.
const LEVELS: RangeInclusive<i64> = 1..=20;
/// The one of a competition between nations that says none.
const BETWEEN_NATIONS: i64 = 5;
/// The one of a league of a state that says none.
const A_STATE: i64 = 5;
/// How far below the first division of its country a cup is.
const BELOW_THE_LEAGUE: i64 = 2;
/// The leagues the line goes by have so many clubs: a division with more is a list of all the others.
const LEAGUE: RangeInclusive<i64> = 8..=40;
/// With fewer leagues than these the database gives no line, and this one holds: where it crosses, and what a point of the clubs' mean gives.
const FEW: usize = 10;
const LINE: (f64, f64) = (-1.15, 0.0026);
/// The clubs of a league whose file does not say how many.
const A_FIRST_DIVISION: usize = 12;

/// Where the reputation of a competition comes from, when its `reputation` says nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Database,
    /// `new_competition.reputation`
    NewCompetition,
    Clubs,
    /// The first division of its country.
    League,
    BetweenNations,
    /// The usual one of a league of a state.
    State,
}

pub struct Standing<'a> {
    db: &'a Database,
    files: BTreeMap<&'a str, &'a Json>,
    line: (f64, f64),
}

/// Whether the clubs of a league are the ones that have it as their other division, as a state's league.
fn by_state(file: &Json) -> bool {
    file.at("table.club_field").str() == Some("reserve_division")
}

fn division(club: &Club, state: bool) -> i32 {
    if state { club.reserve_division } else { club.division }
}

fn mean(clubs: &[&Club]) -> f64 {
    clubs.iter().map(|c| c.reputation as f64).sum::<f64>() / clubs.len().max(1) as f64
}

/// The line through the leagues of the database, by least squares: the reputation of each by the mean of its clubs'.
fn line(db: &Database) -> (f64, f64) {
    let mut of: HashMap<i32, (i64, i64)> = HashMap::new();
    for c in db.clubs.iter().filter(|c| c.division >= 0) {
        let (n, sum) = of.entry(c.division).or_default();
        (*n, *sum) = (*n + 1, *sum + c.reputation as i64);
    }
    let league = |c: &&Comp| !c.national_teams && c.nation >= 0 && LEVELS.contains(&(c.reputation as i64));
    let points: Vec<(f64, f64)> = db.comps.iter().filter(league).filter_map(|c| {
        let (n, sum) = of.get(&c.id).filter(|x| LEAGUE.contains(&x.0))?;
        Some((*sum as f64 / *n as f64, c.reputation as f64))
    }).collect();
    let n = points.len() as f64;
    let (x, y) = points.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
    let (xy, xx) = points.iter().fold((0.0, 0.0), |s, p| (s.0 + (p.0 - x) * (p.1 - y), s.1 + (p.0 - x) * (p.0 - x)));
    // (stronger clubs that give a lower level are of a database whose numbers say nothing)
    if points.len() < FEW || xx <= 0.0 || xy <= 0.0 { LINE } else { (y - xy / xx * x, xy / xx) }
}

impl<'a> Standing<'a> {
    /// `files`: the ones in force, whole, by their keys (`nation:<id>` a nation's).
    pub fn new(db: &'a Database, files: impl IntoIterator<Item = (&'a str, &'a Json)>) -> Standing<'a> {
        Standing { db, files: files.into_iter().collect(), line: line(db) }
    }

    /// The row of the database a file is of: by its names or, of a new competition, by the one it is to have, as the game finds it.
    pub fn row(&self, key: &str) -> Option<&'a Comp> {
        let file = self.files.get(key)?;
        self.db.comp(names(file)).or_else(|| self.db.comp(texts(file.at("new_competition.name"))).filter(|_| original(key).is_none()))
    }

    /// The reputation of a competition whose `reputation` says nothing, and where it comes from; `None` for a file that is not there.
    pub fn without_its_own(&self, key: &str) -> Option<(i64, Source)> {
        let file = self.files.get(key)?;
        if let Some(row) = self.row(key).filter(|row| row.reputation > 0) {
            return Some((row.reputation as i64, Source::Database));
        }
        if let Some(n) = file.at("new_competition.reputation").int() {
            // (a cup is written beside a first division that may have less here than its file was made for: it is never above it)
            let most = file.at("identity.nation").str().filter(|_| !is_league(file)).map_or(*LEVELS.end(), |nation| self.first_division(nation));
            return Some((n.clamp(*LEVELS.start(), most.max(*LEVELS.start())), Source::NewCompetition));
        }
        let Some(nation) = file.at("identity.nation").str() else { return Some((BETWEEN_NATIONS, Source::BetweenNations)) };
        if is_league(file) && by_state(file) && self.row(key).is_none_or(|row| !self.db.clubs.iter().any(|c| c.reserve_division == row.id)) {
            return Some((A_STATE, Source::State)); // the database does not say which clubs are of a state, and the best of the country are not
        }
        if is_league(file) {
            return Some((self.level(&self.clubs(key, nation)), Source::Clubs));
        }
        Some(((self.first_division(nation) - BELOW_THE_LEAGUE).max(*LEVELS.start()), Source::League))
    }

    fn level(&self, clubs: &[&Club]) -> i64 {
        ((self.line.0 + self.line.1 * mean(clubs)).round() as i64).clamp(*LEVELS.start(), *LEVELS.end())
    }

    /// The reputation of the first division of a country, or the one it would have of the best clubs.
    fn first_division(&self, nation: &str) -> i64 {
        let own = |key: &str| self.files.get(key)?.get("reputation").int().or_else(|| Some(self.without_its_own(key)?.0));
        let said = self.files.get(format!("nation:{nation}").as_str()).and_then(|f| f.at("roles.top_league").str()).filter(|k| self.files.get(k).is_some_and(|f| is_league(f)));
        let first = said.or_else(|| self.leagues(nation, false).into_iter().find(|l| l.0 == 0).map(|l| l.1));
        first.and_then(own).unwrap_or_else(|| self.level(&self.best(nation).into_iter().take(A_FIRST_DIVISION).collect::<Vec<_>>()))
    }

    /// The clubs of a country, the best first; its national team is no club.
    fn best(&self, nation: &str) -> Vec<&'a Club> {
        let file = self.files.get(format!("nation:{nation}").as_str());
        let Some(row) = file.and_then(|f| names(f).find_map(|n| self.db.nation(n))).or_else(|| self.db.nation(nation)) else { return Vec::new() };
        let mut out: Vec<&Club> = self.db.clubs.iter().filter(|c| c.nation == row.id && !c.name.is_empty() && folded(&c.name) != folded(&row.name)).collect();
        out.sort_by_key(|c| (-c.reputation, c.id));
        out
    }

    /// How many leagues a league has above it.
    fn depth(&self, key: &str) -> i64 {
        let above = |k: &str| { let of = self.files.get(k)?.at("rules.league_above"); of.str().or(of.get("id").str()) };
        let links = std::iter::successors(above(key), |k| above(k)).take(16).filter(|k| self.files.contains_key(k)).count() as i64;
        links.max(self.files.get(key).and_then(|f| f.at("identity.tier").int()).unwrap_or(1) - 1)
    }

    /// The leagues of a country, from the top, each with how many it has above it.
    fn leagues(&self, nation: &str, state: bool) -> Vec<(i64, &'a str)> {
        let of = |f: &Json| f.at("identity.nation").str() == Some(nation) && is_league(f) && by_state(f) == state && !crate::teams::youth(f);
        let mut out: Vec<_> = self.files.iter().filter(|(_, f)| of(f)).map(|(k, _)| (self.depth(k), *k)).collect();
        out.sort_unstable();
        out
    }

    /// The clubs of a league: the ones its division has in the database, or the best of its country that the leagues above it leave.
    fn clubs(&self, key: &str, nation: &str) -> Vec<&'a Club> {
        let state = by_state(self.files[key]);
        let there = |key: &str, of: &mut dyn Iterator<Item = &'a Club>| -> Vec<&'a Club> {
            self.row(key).map_or(Vec::new(), |row| of.filter(|c| division(c, state) == row.id).collect())
        };
        let own = there(key, &mut self.db.clubs.iter());
        if !own.is_empty() {
            return own;
        }
        let (best, mut taken) = (self.best(nation), HashSet::new());
        let left = |key: &str, taken: &HashSet<i32>| -> Vec<&'a Club> {
            let many = self.files[key].at("table.clubs").int().and_then(|n| usize::try_from(n).ok()).unwrap_or(A_FIRST_DIVISION);
            best.iter().filter(|c| !taken.contains(&c.id)).take(many).copied().collect()
        };
        let depth = self.depth(key);
        for (_, above) in self.leagues(nation, state).into_iter().filter(|l| l.0 < depth) {
            let mut clubs = there(above, &mut best.iter().copied());
            if clubs.is_empty() {
                clubs = left(above, &taken);
            }
            taken.extend(clubs.iter().map(|c| c.id));
        }
        left(key, &taken)
    }
}

fn is_league(file: &Json) -> bool {
    file.at("class.type").str() == Some("league")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::tests::{folder, CLUBS};

    /// Brazil with 60 clubs, from 8000 down by 100, and `leagues` leagues of ten clubs somewhere else, each 500 above the one before
    /// and one level up.
    fn database(leagues: i32) -> Database {
        let f = folder(&format!("standing_{leagues}_{:?}", std::thread::current().id()), CLUBS); // (two tests at once ask for the same leagues)
        let mut db = Database::open(&f.0).unwrap();
        let (club, comp) = (db.clubs[0].clone(), db.comps[0].clone());
        db.clubs.retain(|c| c.name == "Brazil"); // the national team, which is no club
        (db.clubs[0].reputation, db.clubs[0].division) = (9999, -1);
        let mut add = |division: i32, nation: i32, reputation: i32| {
            let id = db.clubs.len() as i32 + 10;
            db.clubs.push(Club { id, name: format!("Club {id}"), nation, division, reputation, ..club.clone() });
        };
        (0..60).for_each(|k| add(-1, 0, 8000 - 100 * k));
        (0..10 * leagues).for_each(|k| add(100 + k / 10, 1, 1000 + 500 * (k / 10)));
        db.comps.extend((0..leagues).map(|k| Comp { id: 100 + k, name: format!("League {k}"), nation: 1, reputation: 3 + k, ..comp.clone() }));
        db
    }

    fn file(id: &str, more: &str) -> (String, Json) {
        (id.to_string(), Json::parse(&format!(r#"{{"kind": "competition", "id": "{id}", {more}}}"#)).unwrap())
    }

    fn of(db: &Database, files: &[(String, Json)], id: &str) -> (i64, Source) {
        Standing::new(db, files.iter().map(|(k, f)| (k.as_str(), f))).without_its_own(id).unwrap()
    }

    #[test]
    fn the_line_of_the_database() {
        let (a, b) = line(&database(12));
        assert!((a - 1.0).abs() < 1e-9 && (b - 0.002).abs() < 1e-9, "{a} {b}"); // 1000 is 3, 1500 is 4
        assert_eq!(line(&database(9)), LINE);
    }

    #[test]
    fn a_competition_the_database_lacks() {
        let db = database(12);
        let league = |id: &str, clubs: i64, more: &str| file(id, &format!(r#""identity": {{"nation": "bra"}}, "class": {{"type": "league"}}, "table": {{"clubs": {clubs}}}, "rules": {{{more}}}"#));
        let mut files = vec![league("x_first", 11, ""), league("x_second", 11, r#""league_above": "x_first""#), league("x_all", 400, r#""league_above": "x_second""#),
            file("x_cup", r#""identity": {"nation": "bra"}, "class": {"type": "cup"}"#), file("x_world", r#""identity": {"confederation": "fifa"}, "class": {"type": "cup"}"#),
            file("x_there", r#""identity": {"db": "Série A", "nation": "eng"}, "class": {"type": "league"}, "new_competition": {"reputation": 3}"#),
            file("x_new", r#""identity": {"nation": "eng"}, "class": {"type": "league"}, "new_competition": {"name": "New", "reputation": 25}"#),
            ("nation:bra".to_string(), Json::parse(r#"{"kind": "nation", "id": "bra", "identity": {"db": "Brazil"}, "roles": {"top_league": "x_first"}}"#).unwrap())];
        // the best eleven, whose mean is 7500; the next eleven, 6400; the 38 that are left, 3950
        assert_eq!(["x_first", "x_second", "x_all"].map(|id| of(&db, &files, id)), [(16, Source::Clubs), (14, Source::Clubs), (9, Source::Clubs)]);
        assert_eq!((of(&db, &files, "x_cup"), of(&db, &files, "x_world")), ((14, Source::League), (5, Source::BetweenNations)));
        // the database's own value holds over what is written with the name, and that over the one worked out
        assert_eq!((of(&db, &files, "x_there"), of(&db, &files, "x_new")), ((20, Source::Database), (20, Source::NewCompetition)));
        files[0].1.set("reputation", 2i64);
        assert_eq!(of(&db, &files, "x_cup"), (1, Source::League), "the league's own number is the one in force");
        // a row that says 0 has its clubs, and no country in the files or without a club is an error
        let mut db = database(12);
        db.comps[0].reputation = 0;
        db.clubs.iter_mut().filter(|c| c.division == 104).for_each(|c| c.division = 0);
        files[5].1.remove("new_competition");
        assert_eq!(of(&db, &files, "x_there"), (7, Source::Clubs));
        files.push(file("y_first", r#""identity": {"nation": "nowhere"}, "class": {"type": "league"}"#));
        files.push(file("y_cup", r#""identity": {"nation": "nowhere"}, "class": {"type": "cup"}"#));
        assert_eq!((of(&db, &files, "y_first").0, of(&db, &files, "y_cup").0), (1, 1));
    }
    /// The whole catalogue on a database: `STANDING=DATA;CATALOGUE cargo test --release the_catalogue_on_a_database -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_catalogue_on_a_database() {
        let said = std::env::var("STANDING").unwrap();
        let (data, catalogue) = said.split_once(';').unwrap();
        let db = Database::open(std::path::Path::new(data)).unwrap();
        for country in std::fs::read_dir(catalogue).unwrap().flatten().map(|e| e.path().join("2026")).filter(|p| p.is_dir()) {
            let read = |p: std::path::PathBuf| Json::parse(&std::fs::read_to_string(p).ok()?).ok();
            let mine = std::fs::read_dir(country).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).filter_map(|e| read(e.path())).filter_map(|f| Some((crate::pack::key_of(&f)?, crate::pack::whole(&f).into_owned())));
            let files: Vec<(String, Json)> = mine.collect();
            let standing = Standing::new(&db, files.iter().map(|(k, f)| (k.as_str(), f)));
            for (k, _) in files.iter().filter(|(k, _)| !k.contains(':')) {
                if let Some((n, from)) = standing.without_its_own(k) {
                    println!("LEVEL {k} {n} {from:?}");
                }
            }
        }
    }
}
