//! The running career as the sources of a competition's entrants see it (`cm0102_central::entrants`): who the clubs are,
//! what this career plays, who won, and the game's own sorts and draws.

use super::central_play::Play;
use super::*;
use cm0102_central::entrants::{entrants, Club as Sought, Entrant, World};
use cm0102_central::json::Json;
use cm0102_central::rules::of_nations;
use cm0102_central::teams;
use std::ops::Range;
use std::sync::Mutex;

/// The running career, for the sources of the entrants of a competition. The clubs are the rows of the club table, and so
/// are the national teams (`teams`): the first team of each country, then the second ones, at the end of it.
pub(crate) struct Career {
    teams: bool,
    /// The competition the sources are of, and its season.
    own: Option<(&'static str, i32)>,
}

/// The same for a competition of clubs.
#[allow(non_upper_case_globals)]
pub(crate) const Career: Career = Career { teams: false, own: None };

impl Career {
    /// The career as the competition `id` sees it in its season of `year`.
    pub(crate) fn of(id: &'static str, year: i32, file: &Json) -> Career {
        Career { teams: of_nations(file), own: Some((id, year)) }
    }

    /// The row of a club of the history: one the database has closed, of no country, won it once and enters nothing (the
    /// Finnish cup of 2001).
    unsafe fn still_open(&self, club: u32) -> Option<u32> {
        let at = club.checked_sub(read_usize(G_CLUB_TABLE))? / club::SIZE;
        (self.rows().contains(&(at as usize)) && !club_at(at as i32).nation().is_null()).then_some(at)
    }
}

/// The game's comparers: clubs by last season's division and place; by the place alone, the last one first; entries of six
/// bytes by their number, the lowest first; the same, the highest first and of two equal ones the club of lower reputation.
const COMPARE_CLUBS_BY_LAST_DIVISION: u32 = 0x4c0a40;
const COMPARE_CLUBS_WORST_FIRST: u32 = 0x4b0780;
const COMPARE_ENTRIES_BY_NUMBER: u32 = 0x92f660;
const COMPARE_ENTRIES_BY_LEVEL: u32 = 0x522190;
/// Clubs by the latitude of the city of their ground, from the south (`CLUB_LONGITUDE_COMPARE`: the longitude, from the west).
const COMPARE_CLUBS_BY_LATITUDE: u32 = 0x53fd40;

/// The clubs no source takes while the entrants of a competition are being found (`entered`), by their rows.
static OUT: Mutex<Vec<bool>> = Mutex::new(Vec::new());

/// The line of its file each club came in by, of the competition whose entrants are being found (`central_season`).
static TOOK: Mutex<Vec<(u32, i32)>> = Mutex::new(Vec::new());

/// The country of a competition of youth teams while its entrants are being found: a club its file cites is then the one
/// that stands for the team (`central_youth`).
static OF_YOUTH: AtomicU32 = AtomicU32::new(u32::MAX);

/// Who the file of a cup lets in, over the running career, but for the second teams where the country leaves them out.
pub(crate) unsafe fn entered(play: &Play, no_second_teams: bool) -> (Vec<Entrant>, Vec<String>) {
    entered_but(play, |c| no_second_teams && !central_b_teams::first_team(c).is_null())
}

/// The same but for the clubs of `out`, which no source takes; nor a youth team made for its competition.
pub(crate) unsafe fn entered_but(play: &Play, out: impl Fn(Club) -> bool) -> (Vec<Entrant>, Vec<String>) {
    found(play, &play.file, out)
}

/// Who the sources of `file` find for a competition: its own file, or one with the source of a side of a stage alone. In a
/// competition of youth teams they find clubs, the ones with such a team, and the team enters.
pub(crate) unsafe fn found(play: &Play, file: &Json, out: impl Fn(Club) -> bool) -> (Vec<Entrant>, Vec<String>) {
    let (known, youth) = (central_youth::known(), teams::youth(&play.file));
    let list = (0..club_rows()).map(|k| if youth { known.youth(k).is_none() } else { known.made(k) || out(club_at(k as i32)) }).collect();
    *OUT.lock().unwrap_or_else(|e| e.into_inner()) = list;
    let nation = play.file.at("identity.nation").str().filter(|_| youth).and_then(central::nation_row);
    OF_YOUTH.store(nation.unwrap_or(u32::MAX), Relaxed);
    let (mut found, notes) = entrants(file, &play.season, &play.world());
    OF_YOUTH.store(u32::MAX, Relaxed);
    OUT.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let took = core::mem::take(&mut *TOOK.lock().unwrap_or_else(|e| e.into_inner()));
    let took: Vec<(u32, i32)> = found.iter().map(|e| (e.club, took.iter().rfind(|t| t.0 == (e.club as u32)).map_or(-2, |t| t.1))).map(|x| (x.0 as u32, x.1)).collect();
    if youth {
        found.iter_mut().for_each(|e| e.club = known.youth(e.club as u32).unwrap_or(e.club as u32) as usize);
    }
    if central_check::on() && core::ptr::eq(file, &*play.file) {
        central_season::entered(play, &took, &found);
    }
    (found, notes)
}

/// The country whose places in the continental cups a club takes: its own or, of one that plays abroad, the one the file says
/// (`abroad`, if any), or else the one of its league; in no division, its own.
fn places_of(own: u32, abroad: Option<Option<u32>>, league: impl Fn() -> u32) -> u32 {
    abroad.map_or(own, |said| said.or_else(|| Some(league()).filter(|n| *n != u32::MAX)).unwrap_or(own))
}

/// The row of a record (its first dword); `u32::MAX` for none.
unsafe fn row(record: u32) -> u32 {
    if record == 0 { u32::MAX } else { read_u32(record) }
}

/// The clubs that are not national teams (each nation has two rows at the end of the table).
unsafe fn club_rows() -> u32 {
    (read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT)).max(0) as u32
}

/// The clubs of `(club, number)` as the game's sort leaves the entries of a cup: six bytes, the club, the number and zero.
unsafe fn sort_entries(entries: impl Iterator<Item = (u32, u8)>, comparer: u32) -> Vec<u32> {
    let mut rows: Vec<[u8; 6]> = entries.map(|(club, number)| {
        let c = (club as u32).to_le_bytes();
        [c[0], c[1], c[2], c[3], number, 0]
    }).collect();
    exe::crt_qsort(rows.as_mut_ptr() as u32, rows.len() as u32, 6, comparer);
    rows.iter().map(|row| read_usize(row.as_ptr() as u32)).collect()
}

impl World for Career {
    fn clubs(&self) -> usize {
        unsafe { club_rows() as usize }
    }

    fn rows(&self) -> Range<usize> {
        let clubs = self.clubs();
        if self.teams { ((clubs as u32) as usize)..(((clubs + ((unsafe { read_i32(G_NATION_COUNT) }.max(0) as u32) as usize)) as u32) as usize) } else { 0..((clubs as u32) as usize) }
    }

    fn club(&self, k: usize) -> Sought {
        unsafe {
            let c = club_at(k as i32);
            Sought { nation: row(c.nation().addr()), division: row(c.division().addr()), section: row(c.reserve_division().addr()),
                last_division: row(read_usize(c.addr() + club::LAST_DIVISION)), last_position: read_i8(c.addr() + club::LAST_POSITION) as i32,
                continental: c.continental_comp_id(), entry: c.euro_seeding() as i8 as i32 }
        }
    }

    fn b_team(&self, k: usize) -> bool {
        unsafe { !central_b_teams::first_team(club_at(k as i32)).is_null() }
    }

    fn second_team(&self, k: usize) -> bool {
        unsafe { central_names::text(club_at(k as i32).addr() + club::SHORT_NAME).contains('2') }
    }

    fn city(&self, k: usize) -> String {
        unsafe {
            let ground = club_at(k as i32).stadium();
            if ground.is_null() || ground.city() == 0 { String::new() } else { central_names::text(ground.city() + city::NAME) }
        }
    }

    fn named(&self, club: &Json) -> Option<usize> {
        match OF_YOUTH.load(Relaxed) {
            u32::MAX => (central_names::club(club, None).map(|row| row as u32)).map(|x| x as usize),
            nation => unsafe { central_youth::known() }.stand_in(club, nation).map(|x| x as usize),
        }
    }

    fn competition(&self, of: &Json) -> Option<u32> {
        unsafe { central::row_of_ref(of) }
    }

    fn nation(&self, id: &str) -> Option<u32> {
        central::nation_row(id)
    }

    /// In Europe UEFA's table, as this season's distribution left it; elsewhere the world's ranking of the day.
    fn ranked(&self, of: &str, place: usize) -> Option<u32> {
        unsafe {
            let (at, seeding) = (place.checked_sub(1)?, read_usize(G_UEFA_SEEDING));
            if of == "uefa" && seeding != 0 {
                return (at < (read_i8(seeding + uefa_seeding::NATION_COUNT).max(0) as u32 as usize)).then(|| read_u32(seeding_nation_entry(seeding, at as i32)));
            }
            let teams = read_usize(G_NATIONAL_TEAMS);
            let ranking = if teams == 0 { 0 } else { read_usize(teams + national_teams_fields::FIFA_RANKING) };
            let place_of = |nation: Nation| if ranking == 0 { 0 } else { read_i16(ranking_entry(ranking, nation.addr()) + fifa_ranking_entry::POSITION) };
            let continent = central_rows::continent(of);
            let all = (0..read_i32(G_NATION_COUNT).max(0) as u32).map(|k| Nation(read_usize(G_NATION_TABLE) + k * nation::SIZE));
            let mut nations: Vec<(i16, u32)> = all.filter(|n| n.continent() != 0 && (of == "fifa" || n.continent() == continent)).map(|n| (place_of(n), row(n.addr()))).collect();
            nations.sort();
            nations.get(at as usize).map(|n| n.1)
        }
    }

    /// The game's own order of the clubs of a country in Europe (`uefa_compare_seed_clubs`).
    fn in_order(&self, nation: u32) -> Vec<usize> {
        unsafe {
            if self.teams {
                return self.rows().filter(|k| row(club_at(*k as i32).nation().addr()) == nation).map(|x| x as u32).map(|x| x as usize).collect();
            }
            let league = Nation(read_usize(G_NATION_TABLE) + nation as u32 * nation::SIZE).league_selected() != 0;
            let abroad = self.abroad();
            let home = |c: Club, k: u32| {
                let league = || if c.division().is_null() { u32::MAX } else { row(c.division().nation().addr()) };
                places_of(row(c.nation().addr()), abroad.iter().find(|(club, _)| *club == (k as usize)).map(|(_, [_, places])| *places), league)
            };
            let mut clubs: Vec<u32> = (0..club_rows()).filter(|k| home(club_at(*k as i32), *k) == nation && !self.b_team(*k as usize)).collect();
            // (nor a second team that the game does not pair with its club: "1.FC Synot B")
            let named = |k: &u32| (*k, central_names::text(club_at(*k as i32).addr() + club::NAME), central_names::text(club_at(*k as i32).addr() + club::SHORT_NAME));
            let second = teams::Teams::new(clubs.iter().map(named).map(|x| (x.0 as usize, x.1, x.2)).collect(), &[]);
            clubs.retain(|k| second.stands_for(*k as usize).is_none());
            clubs.sort_by_key(|k| {
                let c = club_at(*k as i32);
                let division = c.last_division();
                let (level, place) = if !league || division.is_null() { (-1, 0x7f) } else { (division.reputation() as i32, c.last_position() as i8 as i32) };
                (-level, place, -(c.reputation() as i32))
            });
            clubs.into_iter().map(|x| x as usize).collect::<Vec<_>>()
        }
    }

    /// By the country's file (`roles`): one without a file, or whose competitions this career does not play, has none (its last
    /// winner would be the database's for ever).
    fn role(&self, nation: u32, role: &str) -> Option<u32> {
        let role = role.strip_prefix("nation.")?;
        if unsafe { Nation(read_usize(G_NATION_TABLE) + nation as u32 * nation::SIZE).league_selected() } == 0 {
            return None;
        }
        let (_, file) = central_store::nations().into_iter().find(|(key, _)| central::nation_row(&key["nation:".len()..]) == Some(nation))?;
        unsafe { central::row_of(file.get("roles").get(role).str()?) }
    }

    fn home(&self, competition: u32) -> Option<u32> {
        unsafe { Some(row(Competition(club_comp_record(competition as u32)).nation().addr())).filter(|nation| *nation != u32::MAX) }
    }

    fn suspended(&self, k: usize) -> bool {
        unsafe {
            let club = club_at(k as i32);
            let of = if self.teams { central_rules::Of::NationalTeam } else { central_rules::Of::Clubs };
            !club.nation().is_null() && central_rules::suspended(row(club.nation().addr()), of, self.own.map_or(read_i16(G_CURRENT_DATE_YEAR) as i32, |(_, year)| year))
        }
    }

    fn abroad(&self) -> Vec<(usize, [Option<u32>; 2])> {
        if self.teams { Vec::new() } else { central_rules::clubs_abroad().into_iter().map(|x| (x.0 as usize, x.1)).collect::<Vec<_>>() }
    }

    fn in_confederation(&self, k: usize, confederation: &str) -> bool {
        unsafe {
            let nation = club_at(k as i32).nation();
            confederation == "fifa" || !nation.is_null() && nation.continent() != 0 && nation.continent() == central_rows::continent(confederation)
        }
    }

    fn hosts(&self, of: &Json) -> Vec<u32> {
        self.own.map_or(Vec::new(), |(id, year)| unsafe { central_hosts::of(id, year, of) })
    }

    fn place(&self, side: &str) -> Option<usize> {
        unsafe {
            let (id, _) = self.own?;
            let own = central::row_of(id).map_or(0, |row| central_stages::comp_object(row)); // (none while the career is being made)
            let at = central_stages::club_in(id, own, side)?.checked_sub(read_usize(G_CLUB_TABLE))? / club::SIZE;
            self.rows().contains(&(at as usize)).then_some(at as usize)
        }
    }

    fn lower_divisions(&self, k: u32) -> bool {
        unsafe { Nation(read_usize(G_NATION_TABLE) + k as u32 * nation::SIZE).league_selected() & league_selected::LOWER_DIVISIONS_LOADED != 0 }
    }

    /// The competitions the key nations created so far: a cup asks while its nation's are being created, the leagues first.
    fn plays(&self, competition: u32) -> bool {
        unsafe {
            (0..key_rows() as i32).any(|k| {
                let entry = key_row(k);
                let (comps, count) = (read_usize(entry + KEY_NATION_RECORD_COMPS), read_u32(entry + KEY_NATION_RECORD_COMP_COUNT) as u32);
                comps != 0 && (0..count).any(|i| {
                    let object = read_usize(comps + 4 * i);
                    object != 0 && row(League(object).competition().addr()) == competition
                })
            })
        }
    }

    fn placed(&self, competition: u32, place: u32) -> Option<usize> {
        unsafe {
            (self.still_open(exe::comp_util_get_latest_placed_club(club_comp_record(competition as u32), place as u32))).map(|x| x as usize)
        }
    }

    /// What the career kept (`central_stages::keep_final_table`); before the first edition ends, the clubs of a league by
    /// the second division, the best known first.
    fn final_table(&self, competition: u32) -> Option<Vec<usize>> {
        unsafe {
            let id = central::hub_id_of(competition)?;
            let kept = central_store::state(&central_stages::final_table_of(id));
            if !kept.is_null() {
                return Some(kept.get("clubs").arr().iter().filter_map(|k| k.int().and_then(|k| u32::try_from(k).ok())).filter(|k| self.rows().contains(&(*k as usize))).map(|x| x as usize).collect());
            }
            let by_the_second = central::file(id).is_some_and(|f| f.at("table.club_field").str() == Some("reserve_division"));
            let mut clubs: Vec<usize> = (0..self.clubs()).filter(|k| by_the_second && self.club(*k).section == competition).collect();
            self.order(&mut clubs, "reputation", None);
            by_the_second.then_some(clubs.into_iter().map(|x| x as usize).collect::<Vec<_>>())
        }
    }

    /// The newest row of the competition in the history as it stands: the game's question sorts it again each time, with a
    /// sort that leaves equal rows in any order.
    fn placed_before(&self, competition: u32, place: u32) -> Option<usize> {
        unsafe {
            let record = club_comp_record(competition as u32);
            if central::off_comp(record) {
                return None;
            }
            let rows = (0..read_i32(G_CLUB_COMP_HISTORY_COUNT).max(0) as u32).map(|k| read_usize(G_CLUB_COMP_HISTORY_TABLE) + k * 0x1a);
            let newest = rows.filter(|r| read_usize(r + 4) == record && !still_to_play(*r)).min_by_key(|r| core::cmp::Reverse(read_i16(r + 8)))?; // the first one of the newest year
            let club = [comp_history_row::CHAMPION, comp_history_row::RUNNER_UP, comp_history_row::THIRD_PLACE].get(place as u32 as usize)?;
            self.still_open(read_usize(newest + club)).map(|x| x as usize)
        }
    }

    fn random(&self, n: usize) -> usize {
        unsafe { exe::utils_random(n as i32) as u32 as usize }
    }

    fn order(&self, clubs: &mut Vec<usize>, by: &str, picks: Option<usize>) {
        unsafe {
            let mut list: Vec<u32> = clubs.iter().map(|k| club_at(*k as i32).addr()).collect();
            match self.own.filter(|_| by == "ranking") {
                Some((id, year)) => central_ranking::put_in_order(&mut list, id, year, picks.map(|x| x as u32)),
                None => put_in_order(&mut list, by, picks.map(|x| x as u32)),
            }
            *clubs = list.iter().map(|c| (c - read_usize(G_CLUB_TABLE)) / club::SIZE).map(|x| x as usize).collect();
        }
    }

    fn by_class(&self, list: &mut [Entrant]) {
        unsafe {
            let address = |e: &Entrant| club_at(e.club as i32).addr();
            let clubs = sort_entries(list.iter().map(|e| (address(e), e.class)), COMPARE_ENTRIES_BY_LEVEL);
            list.sort_by_key(|e| clubs.iter().position(|c| *c == address(e)));
        }
    }

    fn state_place(&self, division: u32, club: usize) -> i32 {
        unsafe { central::hub_id_of(division).map_or(0, |id| central_turnover::state_place(id, club as u32)) }
    }

    fn state_of(&self, competition: u32) -> Option<Vec<u32>> {
        unsafe { central_turnover::state_of(competition) }
    }

    fn reputation(&self, club: usize) -> i32 {
        unsafe { club_at(club as i32).reputation() as i32 }
    }

    fn out(&self, club: usize) -> bool {
        OUT.lock().unwrap_or_else(|e| e.into_inner()).get(club as usize) == Some(&true)
    }

    fn took(&self, club: usize, line: i32) {
        TOOK.lock().unwrap_or_else(|e| e.into_inner()).push((club as u32, line));
    }
}

/// Puts clubs in an order for a competition in its season: one of the ones below, or its "ranking".
pub(crate) unsafe fn put_in_order_of(play: &Play, list: &mut [u32], by: &str, picks: Option<u32>) {
    if by == "ranking" { central_ranking::put_in_order(list, play.id, play.season.year, picks) } else { put_in_order(list, by, picks) }
}

/// Puts clubs in an order: "reputation", "strength", "position" (last season's), "worst" (the same, from the last),
/// "last_season" (its division, then its place), "latitude" or "longitude" (of the city of its ground), or drawn; with
/// `picks`, the best three times as many are drawn after it.
pub(crate) unsafe fn put_in_order(list: &mut [u32], by: &str, picks: Option<u32>) {
    let (at, n) = (list.as_mut_ptr() as u32, list.len() as u32);
    let best = picks.map(|p| p.min(list.len() as u32) as u32);
    match (by, best) {
        ("reputation", Some(p)) => exe::comp_util_sort_and_shuffle_top_clubs(at, n, p),
        ("reputation", None) => exe::crt_qsort(at, n, 4, FN_COMPARE_CLUBS_BY_REPUTATION_DESC_NULLS_LAST),
        ("strength" | "position" | "worst" | "last_season" | "latitude" | "longitude", p) => {
            match by {
                "strength" => exe::comp_util_sort_clubs_by_strength(at, n as i32),
                "position" => {
                    let sorted = sort_entries(list.iter().map(|c| (*c, Club(*c).last_position())), COMPARE_ENTRIES_BY_NUMBER);
                    list.copy_from_slice(&sorted);
                }
                "worst" => exe::crt_qsort(at, n, 4, COMPARE_CLUBS_WORST_FIRST),
                "latitude" => exe::crt_qsort(at, n, 4, COMPARE_CLUBS_BY_LATITUDE),
                "longitude" => exe::crt_qsort(at, n, 4, CLUB_LONGITUDE_COMPARE),
                _ => exe::crt_qsort(at, n, 4, COMPARE_CLUBS_BY_LAST_DIVISION),
            }
            if let Some(p) = p {
                exe::comp_util_shuffle_pointer_array(at, (3 * p).min(n));
            }
        }
        _ => exe::comp_util_shuffle_pointer_array(at, best.map_or(n, |p| (3 * p).min(n))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A club at home; one abroad, whose file names the country (3) or not, in the league of country 2 or in no division.
    #[test]
    fn whose_places_a_club_takes() {
        let of = |abroad, league| places_of(1, abroad, || league);
        assert_eq!([of(None, 2), of(Some(Some(3)), 2), of(Some(None), 2), of(Some(None), u32::MAX)], [1, 3, 2, 1]);
    }
}
