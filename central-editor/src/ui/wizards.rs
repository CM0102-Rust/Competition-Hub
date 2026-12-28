//! What is made step by step: a competition, a playable nation, a pack; and an import, with the clubs that were not found.

use super::form::{add_button, flow};
use super::picker::{self, Item};
use super::theme::{self, colors, small};
use super::{side, App, Page};
use crate::hub::lang::{pick, Lang};
use crate::hub::schema::{self, words};
use crate::model::bracket::counted;
use crate::model::exchange::{self, Choice, Import};
use crate::model::project::{self, Status};
use crate::model::tree::word;
use crate::model::wizard::{self, clubs_of, Division, NewCompetition, NewNation, MAX_DIVISIONS};
use eframe::egui::{self, collapsing_header::CollapsingState, Align, DragValue, Id, Layout, RichText, TextEdit, Ui};
use std::collections::BTreeSet;
use std::rc::Rc;

fn heading(ui: &mut Ui, name: &str, help: &str) {
    ui.add_space(6.0);
    ui.label(theme::title(name, 24.0));
    ui.label(small(ui, help).size(14.0));
    ui.add_space(8.0);
}

fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32) {
    ui.add(TextEdit::singleline(text).hint_text(hint).desired_width(width).margin(egui::Margin::symmetric(8, 5)));
}

/// The button that makes it, the one that gives up, and what is missing; whether each was clicked.
fn buttons(ui: &mut Ui, make: &str, missing: Option<&str>, lang: Lang) -> (bool, bool) {
    ui.horizontal(|ui| {
        let made = theme::primary(ui, make, missing.is_none()).clicked();
        let gave_up = ui.button(pick(lang, "Cancel", "Cancelar")).clicked();
        if let Some(m) = missing {
            ui.label(RichText::new(m).size(13.5).color(colors(ui).yellow));
        }
        (made, gave_up)
    }).inner
}

/// The season a new file is made for, the one the calendars show.
fn season(ui: &mut Ui, year: &mut i32, lang: Lang) {
    theme::setting(ui, pick(lang, "Season", "Temporada"), pick(lang, "The dates and the rules copied are the ones of this season", "As datas e as regras copiadas são as desta temporada"), |ui| {
        ui.horizontal(|ui| {
            ui.add(DragValue::new(year).range(1990..=2100).speed(0.05));
            ui.label(small(ui, format!("{year}/{:02}", (*year + 1) % 100)));
        });
    });
}

// ------------------------------------------------------------------------------------------------ a competition

pub struct CompetitionPage {
    pub n: NewCompetition,
    /// One the database does not have.
    pub new: bool,
}

impl CompetitionPage {
    /// With the rules of `from`, for a competition of the database when one was picked.
    pub fn start(app: &App, from: Option<&str>, comp: Option<i32>, nation: Option<i32>) -> CompetitionPage {
        let p = &app.project;
        let nations = || p.files().map(|x| x.0).filter(|k| k.starts_with("nation:"));
        // (a friendly one is of no nation: it is still to be chosen)
        let of_from = from.and_then(|k| p.file(k)).and_then(|f| f.at("identity.nation").str()).map(|n| if p.file(&format!("nation:{n}")).is_some() { n.to_string() } else { String::new() });
        let nation = match nation {
            Some(id) => nations().find(|k| p.nation_id(k) == Some(id)).map(|k| k["nation:".len()..].to_string()),
            None if comp.is_some() => None,
            // with nothing open it is still to be chosen
            None if from.is_none() => Some(String::new()),
            None => of_from,
        };
        let same = |k: &&String| p.file(k).is_some_and(|f| f.at("identity.nation").str() == nation.as_deref()) && project::is_comp(k);
        let from = from.map(str::to_string).or_else(|| p.files().map(|x| x.0).find(same).cloned()).unwrap_or_default();
        let confederation = nation.is_none().then(|| p.file(&from).and_then(|f| f.at("identity.confederation").str()).unwrap_or("fifa").to_string());
        CompetitionPage {
            n: NewCompetition { from, nation, confederation, comp, name: String::new(), short: String::new(), abbreviation: String::new(), reputation: 10 },
            new: comp.is_none(),
        }
    }
}

pub fn competition(app: &mut App, ui: &mut Ui) {
    let lang = app.lang;
    let t = |en, pt| pick(lang, en, pt);
    let mut w = match app.competition.take() {
        Some(w) => w,
        None => CompetitionPage::start(app, None, None, None),
    };
    heading(ui, t("New competition", "Competição nova"), t("It starts with the rules, the calendar and the stages of another one; everything can be changed after.", "Ela começa com as regras, o calendário e as fases de outra; tudo pode ser mudado depois."));
    let (mut made, mut gave_up, mut year) = (None, false, app.year);
    theme::card(ui, |ui| {
        let (p, lists) = (&app.project, &app.lists);
        let place = match w.n.confederation.as_deref() {
            None => t("The nation of its clubs, or the confederation", "O país dos clubes dela, ou a confederação"),
            Some("fifa" | "caf") => t("Every career plays it", "Toda carreira a joga"),
            Some(_) => t("A career with a nation of the continent plays it", "Joga nela a carreira que tem um país do continente"),
        };
        theme::setting(ui, t("Where it is played", "Onde é jogada"), place, |ui| {
            let mut national = w.n.nation.is_some();
            if theme::choice(ui, &mut national, &[(true, t("In a nation", "Num país")), (false, t("Between nations", "Entre países"))]) {
                (w.n.nation, w.n.confederation) = if national { (Some(String::new()), None) } else { (None, Some("fifa".to_string())) };
                w.n.comp = None;
            }
            match (&w.n.nation, &w.n.confederation) {
                (Some(n), _) => {
                    let shown = if n.is_empty() { t("Choose the nation", "Escolher o país").to_string() } else { p.name(&format!("nation:{n}")) };
                    if let Some(x) = picker::picker(ui, Id::new("new competition nation"), shown, 300.0, lang, || lists.nations.clone()) {
                        (w.n.nation, w.n.comp) = (Some(x.value), None);
                    }
                }
                (_, c) => {
                    let shown = word(words::CONFEDERATIONS, c.as_deref().unwrap_or(""), lang).to_string();
                    if let Some(x) = picker::picker(ui, Id::new("new competition confederation"), shown, 300.0, lang, || picker::words(words::CONFEDERATIONS, lang)) {
                        (w.n.confederation, w.n.comp) = (Some(x.value), None);
                    }
                }
            }
        });
        theme::setting(ui, t("Which one", "Qual"), t("One the database has and the game does not set up, or one with a new name", "Uma que a base tem e o jogo não monta, ou uma com nome novo"), |ui| {
            theme::choice(ui, &mut w.new, &[(false, t("From the database", "Da base")), (true, t("With a new name", "Com nome novo"))]);
            if w.new {
                w.n.comp = None;
                ui.horizontal_wrapped(|ui| {
                    field(ui, &mut w.n.name, t("Name", "Nome"), 260.0);
                    field(ui, &mut w.n.short, t("Short name", "Nome curto"), 150.0);
                    field(ui, &mut w.n.abbreviation, t("Letters", "Sigla"), 60.0);
                });
                ui.horizontal(|ui| {
                    ui.label(small(ui, t("Reputation", "Reputação")));
                    ui.add(DragValue::new(&mut w.n.reputation).range(1..=20).speed(0.05));
                });
                return;
            }
            let Some(db) = &p.db else {
                ui.label(small(ui, t("Open the game's folder to pick from its competitions", "Abra a pasta do jogo para escolher entre as competições dela")));
                return;
            };
            let area = match &w.n.nation {
                Some(n) => p.nation_id(&format!("nation:{n}")),
                None => None,
            };
            let taken: BTreeSet<i32> = p.files().filter_map(|(k, _)| p.comp_id(k)).collect();
            let items = || {
                let free = db.comps.iter().filter(|c| !c.name.is_empty() && !taken.contains(&c.id) && if w.n.nation.is_some() { Some(c.nation) == area } else { c.nation < 0 });
                Rc::new(free.map(|c| Item::new(c.id.to_string(), c.name.as_str(), "")).collect())
            };
            let shown = w.n.comp.and_then(|id| db.comps.iter().find(|c| c.id == id)).map_or(t("Choose the competition", "Escolher a competição"), |c| c.name.as_str()).to_string();
            if let Some(x) = picker::picker(ui, Id::new("new competition comp"), shown, 300.0, lang, items) {
                w.n.comp = x.value.parse().ok();
            }
        });
        theme::setting(ui, t("Rules copied from", "Regras copiadas de"), t("The competition most like it", "A competição mais parecida"), |ui| {
            let shown = if w.n.from.is_empty() { t("Choose", "Escolher").to_string() } else { p.name(&w.n.from) };
            if let Some(x) = picker::picker(ui, Id::new("new competition from"), shown, 300.0, lang, || lists.comps.clone()) {
                w.n.from = x.value;
            }
        });
        season(ui, &mut year, lang);
        let result = match w.n.nation.as_deref() {
            Some("") => Err(t("choose the nation or the confederation", "escolha o país ou a confederação").to_string()),
            _ if !w.new && w.n.comp.is_none() => Err(t("choose the competition", "escolha a competição").to_string()),
            _ => wizard::competition(p, &w.n, year, lang),
        };
        if let Ok(files) = &result {
            ui.label(small(ui, format!("{} central\\{}", t("It will be saved in", "Vai ser gravada em"), p.path_of(&files[0].0))));
        }
        ui.add_space(4.0);
        let (create, cancel) = buttons(ui, t("Make the competition", "Criar a competição"), result.as_ref().err().map(String::as_str), lang);
        gave_up = cancel;
        made = result.ok().filter(|_| create);
    });
    app.set_year(year);
    match made {
        Some(files) => {
            let key = files[0].0.clone();
            app.project.change(files.into_iter().map(|(k, f)| (k, Some(f))).collect(), None, "");
            app.open_file(&key);
        }
        None if gave_up => app.page = Page::Home,
        None => app.competition = Some(w),
    }
}

// ------------------------------------------------------------------------------------------------ a nation

pub struct NationPage {
    pub n: NewNation,
    each: usize,
}

impl NationPage {
    pub fn start(app: &App, nation: i32) -> NationPage {
        let n = NewNation::propose(&app.project, nation, app.year);
        let each = n.divisions.first().map_or(12, |d| d.clubs.len()).max(4);
        NationPage { n, each }
    }
}

/// Which competition of the database a division or a cup is, or its new name.
fn which(ui: &mut Ui, app: &App, nation: i32, d: &mut Division, id: Id) {
    let lang = app.lang;
    let t = |en, pt| pick(lang, en, pt);
    let Some(db) = &app.project.db else { return };
    let shown = d.comp.and_then(|c| db.comps.iter().find(|x| x.id == c)).map_or(t("A new one", "Uma nova").to_string(), |c| c.name.clone());
    let items = || {
        let mut comps: Vec<_> = db.comps.iter().filter(|c| c.nation == nation && !c.name.is_empty()).collect();
        comps.sort_by_key(|c| -c.reputation);
        Rc::new(std::iter::once(Item::new("", t("A new one", "Uma nova"), "")).chain(comps.iter().map(|c| Item::new(c.id.to_string(), c.name.as_str(), t("of the database", "da base")))).collect())
    };
    ui.horizontal(|ui| {
        if let Some(x) = picker::picker(ui, id, shown, 260.0, lang, items) {
            d.comp = x.value.parse().ok();
            if d.comp.is_some() {
                d.name = x.name;
            }
        }
        if d.comp.is_none() {
            field(ui, &mut d.name, t("Name", "Nome"), 240.0);
        }
    });
}

pub fn nation(app: &mut App, ui: &mut Ui) {
    let lang = app.lang;
    let t = |en, pt| pick(lang, en, pt);
    let mut w = app.nation.take();
    heading(ui, t("New playable nation", "País jogável novo"), t("The game sets its competitions up from the clubs of the database, whatever division they are in.", "O jogo monta as competições dele com os clubes da base, estejam na divisão que estiverem."));
    let (mut made, mut gave_up, mut year) = (None, false, app.year);
    let mut start = None;
    theme::card(ui, |ui| {
        let p = &app.project;
        let Some(db) = &p.db else {
            ui.label(t("Open the game's folder first: the nations and their clubs come from its database.", "Abra antes a pasta do jogo: os países e os clubes vêm da base dela."));
            return;
        };
        theme::setting(ui, t("Nation", "País"), t("One without a file yet", "Um que ainda não tem arquivo"), |ui| {
            let taken: BTreeSet<i32> = p.files().filter(|(k, _)| k.starts_with("nation:")).filter_map(|(k, _)| p.nation_id(k)).collect();
            let items = || {
                let mut count = std::collections::HashMap::new();
                project::clubs(db).for_each(|c| *count.entry(c.nation).or_insert(0i64) += 1);
                let mut free: Vec<_> = db.nations.iter().filter(|n| !n.name.is_empty() && !taken.contains(&n.id)).collect();
                free.sort_by_key(|n| crate::model::tree::fold(&n.name));
                Rc::new(free.iter().map(|n| Item::new(n.id.to_string(), n.name.as_str(), counted(*count.get(&n.id).unwrap_or(&0), t("club", "clube"), t("clubs", "clubes")))).collect())
            };
            let shown = w.as_ref().and_then(|w| db.nations.iter().find(|n| n.id == w.n.nation)).map_or(t("Choose the nation", "Escolher o país"), |n| n.name.as_str()).to_string();
            if let Some(x) = picker::picker(ui, Id::new("new nation"), shown, 300.0, lang, items) {
                start = x.value.parse().ok();
            }
        });
        let Some(w) = &mut w else { return };
        theme::setting(ui, t("Rules copied from", "Regras copiadas de"), t("Season, windows, squad, discipline and the way the leagues are played", "Temporada, janelas, elenco, disciplina e o jeito de jogar as ligas"), |ui| {
            let shown = p.name(&w.n.rules);
            if let Some(x) = picker::picker(ui, Id::new("new nation rules"), shown, 300.0, lang, || app.lists.nations.clone()) {
                w.n.rules = format!("nation:{}", x.value);
            }
        });
        season(ui, &mut year, lang);
        theme::setting(ui, t("Divisions", "Divisões"), t("Clubs that go up and down between two of them", "Clubes que sobem e caem entre duas delas"), |ui| {
            ui.horizontal(|ui| {
                let mut count = w.n.divisions.len();
                if ui.add(DragValue::new(&mut count).range(1..=MAX_DIVISIONS).speed(0.03)).changed() {
                    w.n.resize(p, count);
                }
                ui.label(small(ui, t("divisions", "divisões")));
                ui.add_space(10.0);
                ui.add(DragValue::new(&mut w.n.exchanged).range(0..=8).speed(0.03));
                ui.label(small(ui, t("go up and down", "sobem e caem")));
            });
            ui.horizontal(|ui| {
                if ui.button(t("Fill by reputation", "Preencher pela reputação")).on_hover_text(t("The most reputed clubs of the nation, from the first division down", "Os clubes de mais reputação do país, da primeira divisão para baixo")).clicked() {
                    w.n.by_reputation(p, w.each);
                }
                ui.add(DragValue::new(&mut w.each).range(4..=32).speed(0.05));
                ui.label(small(ui, t("clubs in each", "clubes em cada")));
            });
        });
    });
    if let Some(w) = &mut w {
        let p = &app.project;
        let db = p.db.as_ref();
        let clubs = db.map(|db| clubs_of(db, w.n.nation)).unwrap_or_default();
        for i in 0..w.n.divisions.len() {
            let placed: BTreeSet<i32> = w.n.divisions.iter().flat_map(|d| d.clubs.iter().copied()).collect();
            theme::card(ui, |ui| {
                let d = &mut w.n.divisions[i];
                ui.horizontal(|ui| {
                    ui.label(theme::title(format!("{} {}", t("Division", "Divisão"), i + 1), 17.0));
                    ui.label(small(ui, counted(d.clubs.len() as i64, t("club", "clube"), t("clubs", "clubes"))));
                });
                which(ui, app, w.n.nation, d, Id::new(("division", i)));
                ui.add_space(4.0);
                let mut out = None;
                flow(ui, d.clubs.len(), 210.0, |ui, k| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if theme::mini(ui, "✖", t("Take out", "Tirar"), 20.0, None).clicked() {
                            out = Some(k);
                        }
                        let name = clubs.iter().find(|c| c.id == d.clubs[k]).map_or("?", |c| c.name.as_str());
                        ui.add(egui::Label::new(RichText::new(name).size(14.0)).truncate());
                    });
                });
                if let Some(k) = out {
                    d.clubs.remove(k);
                }
                let r = add_button(ui, t("Club", "Clube"));
                let items = || Rc::new(clubs.iter().filter(|c| !placed.contains(&c.id)).map(|c| Item::new(c.id.to_string(), c.name.as_str(), format!("{} {}", t("reputation", "reputação"), c.reputation))).collect());
                if let Some(id) = picker::open(ui, Id::new(("division club", i)), &r, lang, true, items).and_then(|x| x.value.parse().ok()) {
                    d.clubs.push(id);
                }
            });
        }
        theme::card(ui, |ui| {
            let mut on = w.n.cup.is_some();
            ui.horizontal(|ui| {
                ui.label(theme::title(t("Cup", "Copa"), 17.0));
                if theme::switch(ui, on, true).clicked() {
                    on = !on;
                    w.n.cup = on.then(|| NewNation::propose(p, w.n.nation, year).cup.unwrap_or_default());
                }
                let from = wizard::cup_of(p, &w.n.rules).map_or(String::new(), |k| format!("; {} {}", t("the rules of", "com as regras de"), p.name(k)));
                ui.label(small(ui, format!("{}{from}", t("knockout, with every club of the divisions", "mata-mata, com todos os clubes das divisões"))));
            });
            if let Some(cup) = &mut w.n.cup {
                which(ui, app, w.n.nation, cup, Id::new("cup"));
            }
        });
        theme::card(ui, |ui| {
            let result = wizard::nation(p, &w.n, year, lang);
            if let Ok(files) = &result {
                let names: Vec<String> = files.iter().map(|f| p.path_of(&f.0)).collect();
                ui.label(small(ui, format!("{}: {}", t("Files", "Arquivos"), names.join(", "))));
                ui.add_space(4.0);
            }
            let (create, cancel) = buttons(ui, t("Make the nation", "Criar o país"), result.as_ref().err().map(String::as_str), lang);
            gave_up = cancel;
            made = result.ok().filter(|_| create);
        });
    }
    app.set_year(year);
    if let Some(id) = start {
        w = Some(NationPage::start(app, id));
    }
    match made {
        Some(files) => {
            let first = files.iter().map(|f| f.0.clone()).find(|k| k.starts_with("nation:"));
            app.project.change(files.into_iter().map(|(k, f)| (k, Some(f))).collect(), None, "");
            app.open_file(&first.unwrap_or_default());
        }
        None if gave_up => app.page = Page::Home,
        None => app.nation = w,
    }
}

// ------------------------------------------------------------------------------------------------ import and export

pub struct ImportPage {
    pub name: String,
    pub import: Import,
}

pub fn import(app: &mut App, ui: &mut Ui) {
    let lang = app.lang;
    let t = |en, pt| pick(lang, en, pt);
    heading(ui, t("Import", "Importar"), t("A competition, a nation or a pack, made by you or by others.", "Uma competição, um país ou um pacote, feito por você ou por outros."));
    let mut w = app.import.take();
    let (mut put, mut gave_up) = (false, false);
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            if ui.button(t("Choose the file…", "Escolher o arquivo…")).clicked() {
                if let Some(path) = app.dialog(&["json"]).pick_file() {
                    app.read_import(&path);
                    w = app.import.take();
                }
            }
            if let Some(w) = &w {
                ui.label(&w.name);
            }
        });
        let Some(w) = &mut w else { return };
        let i = &mut w.import;
        if !i.label.is_empty() {
            ui.add_space(6.0);
            ui.label(theme::title(exchange::titled(&i.label, &i.era), 17.0));
        }
    });
    if let Some(w) = &mut w {
        let (p, lists) = (&app.project, &app.lists);
        let i = &mut w.import;
        theme::card(ui, |ui| {
            ui.label(theme::title(counted(i.files.len() as i64, t("file", "arquivo"), t("files", "arquivos")), 17.0));
            ui.add_space(4.0);
            let (files, added, without) = (&i.files, &i.added, &mut i.without);
            flow(ui, files.len(), 340.0, |ui, k| {
                let (key, file) = &files[k];
                let mut on = !without.contains(key);
                ui.horizontal(|ui| {
                    if theme::check(ui, &mut on, false, "").changed() {
                        if on { without.remove(key) } else { without.insert(key.clone()) };
                    }
                    ui.add_space(-12.0); // the box alone is as wide as a row is high
                    let (text, status) = match p.entry(key) {
                        None => (t("new", "novo"), Status::New),
                        Some(e) if e.now.as_ref() == Some(file) => (t("the same", "igual"), Status::Original),
                        Some(e) if e.status() == Status::Original => (t("changes the original", "muda o original"), Status::Edited),
                        Some(_) if added.contains(key) => (t("adds to yours", "soma ao que há"), Status::Edited),
                        Some(_) => (t("takes its place", "troca o que há"), Status::Edited),
                    };
                    let color = side::color_of(ui, status);
                    theme::pill(ui, text, color);
                    ui.add(egui::Label::new(p.name_of(key, file)).truncate());
                });
            });
            let name = |k: &str| i.files.iter().find(|f| f.0 == k).map_or_else(|| p.name(k), |f| p.name_of(k, &f.1));
            if !i.off.is_empty() {
                ui.add_space(4.0);
                let text = format!("{}: {}", t("Turn off", "Desligar"), i.off.iter().map(|k| name(k)).collect::<Vec<_>>().join(", "));
                theme::check(ui, &mut i.turn_off, false, RichText::new(text).size(14.0));
            }
            let mut notes = vec![(t("Ready-made options left out, for competitions that do not exist here", "Opções prontas que ficam de fora, de competições que não existem aqui").to_string(), i.lost.clone()),
                (t("These leave your game, for they are of another era", "Saem do seu jogo, que são de outra época").to_string(), i.gone.iter().map(|k| p.name(k)).collect())];
            for (key, option) in &i.options {
                let what = format!("{} {}", t("Ready-made options, in the page Options of", "Opções prontas, na página Opções de"), name(key));
                match notes.iter_mut().find(|n| n.0 == what) {
                    Some(n) => n.1.push(option.clone()),
                    None => notes.push((what, vec![option.clone()])),
                }
            }
            for (what, names) in notes.iter().filter(|n| !n.1.is_empty()) {
                ui.add_space(4.0);
                ui.label(small(ui, format!("{what}: {}", names.join(", "))));
            }
        });
        let mut missing: Vec<_> = i.missing.iter_mut().filter(|m| !i.without.contains(&m.0.file)).collect();
        if !missing.is_empty() {
            theme::card(ui, |ui| {
                ui.label(theme::title(counted(missing.len() as i64, t("club not found in this database", "clube não encontrado nesta base"), t("clubs not found in this database", "clubes não encontrados nesta base")), 17.0));
                ui.label(small(ui, t("Choose who takes the place of each one. One left as it came is shown by the checks.", "Escolha quem fica no lugar de cada um. O que ficar como veio aparece na validação.")));
                if missing.len() > 3 {
                    ui.horizontal(|ui| {
                        ui.label(t("All of them", "Todos"));
                        let first = missing[0].1;
                        let mut all = Some(first).filter(|c| missing.iter().all(|m| m.1 == *c));
                        if theme::choice(ui, &mut all, &[(Some(Choice::Keep), t("As it came", "Como veio")), (Some(Choice::Leave), t("Take out", "Tirar"))]) {
                            missing.iter_mut().for_each(|m| m.1 = all.unwrap_or(m.1));
                        }
                    });
                }
                ui.add_space(6.0);
                for (k, (club, choice)) in missing.into_iter().enumerate() {
                    let file = i.files.iter().find(|f| f.0 == club.file).map(|f| &f.1);
                    ui.push_id(k, |ui| ui.horizontal(|ui| {
                        theme::column(ui, (ui.available_width() - 450.0).clamp(130.0, 330.0), |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let id = club.id.map(|i| format!(" · ID {i}")).unwrap_or_default();
                            ui.add(egui::Label::new(RichText::new(format!("{}{id}", club.name)).color(colors(ui).text)).truncate());
                            let place = file.map(|f| schema::place(f, &club.path, lang)).unwrap_or_default();
                            let of = file.map(|f| p.name_of(&club.file, f)).unwrap_or_default();
                            ui.add(egui::Label::new(small(ui, format!("{of} > {place}"))).truncate());
                        });
                        let shown = match choice {
                            Choice::Club(id) => RichText::new(p.db.as_ref().and_then(|db| db.club(*id)).map_or("?", |c| c.name.as_str())),
                            _ => RichText::new(t("Choose a club", "Escolher um clube")).italics().color(colors(ui).grey),
                        };
                        let items = || lists.clubs_like(&club.name, exchange::area(p, &i.files, club));
                        if let Some(id) = picker::picker(ui, Id::new(("missing", k)), shown, 260.0, lang, items).and_then(|x| x.value.parse().ok()) {
                            *choice = Choice::Club(id);
                        }
                        let now = *choice;
                        let mut other = if matches!(now, Choice::Club(_)) { None } else { Some(now) };
                        if theme::choice(ui, &mut other, &[(Some(Choice::Keep), t("As it came", "Como veio")), (Some(Choice::Leave), t("Take out", "Tirar"))]) {
                            *choice = other.unwrap_or(now);
                        }
                    }));
                }
            });
        }
        theme::card(ui, |ui| {
            let n = i.files.len() - i.without.len();
            let nothing = (n == 0 && (i.off.is_empty() || !i.turn_off)).then_some(t("nothing chosen", "nada escolhido"));
            (put, gave_up) = buttons(ui, t("Import", "Importar"), nothing, lang);
        });
    }
    // what has no path is of the catalogue, and goes back to it
    let from = if w.as_ref().is_some_and(|w| w.name.is_empty()) { Page::Catalogue } else { Page::Home };
    match w {
        Some(w) if put => {
            let keys = w.import.put(&mut app.project);
            app.say(format!("{}: {}", t("Imported", "Importados"), counted(keys.len() as i64, t("file", "arquivo"), t("files", "arquivos"))), false);
            match &keys[..] {
                [one] if from == Page::Home => app.open_file(one),
                _ => app.page = from,
            }
        }
        Some(_) if gave_up => app.page = from,
        w => app.import = w,
    }
}

pub struct PackPage {
    pub label: String,
    pub era: String,
    pub keys: BTreeSet<String>,
}

impl PackPage {
    /// With what is not the original's.
    pub fn start(app: &App) -> PackPage {
        let p = &app.project;
        let mine = |k: &&String| p.entry(k).is_some_and(|e| e.status() != Status::Original) || p.off().contains(*k);
        PackPage { label: String::new(), era: String::new(), keys: p.files().map(|x| x.0).filter(mine).cloned().collect() }
    }
}

pub fn pack(app: &mut App, ui: &mut Ui) {
    let lang = app.lang;
    let t = |en, pt| pick(lang, en, pt);
    let mut w = match app.pack.take() {
        Some(w) => w,
        None => PackPage::start(app),
    };
    heading(ui, t("Make a pack", "Montar um pacote"), t("Several files in one, with the clubs by ID and name, to work in other databases too.", "Vários arquivos em um, com os clubes por ID e nome, para servir também em outras bases."));
    let (mut save, mut gave_up) = (false, false);
    theme::card(ui, |ui| {
        theme::setting(ui, t("Name", "Nome"), t("By the era: \"Modern England\"", "Pela época: \"Inglaterra moderna\""), |ui| field(ui, &mut w.label, "", 300.0));
        theme::setting(ui, t("Seasons", "Temporadas"), t("The ones it is for: \"2026/27\"", "Aquelas para as quais serve: \"2026/27\""), |ui| field(ui, &mut w.era, "", 160.0));
    });
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(theme::title(t("What goes in it", "O que vai nele"), 17.0));
            ui.label(small(ui, counted(w.keys.len() as i64, t("file", "arquivo"), t("files", "arquivos"))));
        });
        ui.add_space(4.0);
        for b in app.tree.iter() {
            let keys: Vec<&String> = b.key.iter().chain(b.rows.iter().filter_map(|r| r.key.as_ref())).collect();
            if keys.is_empty() {
                continue;
            }
            let n = keys.iter().filter(|k| w.keys.contains(**k)).count();
            let state = CollapsingState::load_with_default_open(ui.ctx(), Id::new(("pack", &b.title)), n > 0 && n < keys.len());
            let mut toggled = None;
            state.show_header(ui, |ui| {
                let mut on = n == keys.len();
                let title = RichText::new(&b.title).color(colors(ui).text);
                if theme::check(ui, &mut on, n > 0 && n < keys.len(), title).changed() {
                    toggled = Some(on);
                }
                ui.label(small(ui, format!("{n}/{}", keys.len())));
            }).body(|ui| {
                flow(ui, keys.len(), 300.0, |ui, i| {
                    let mut on = w.keys.contains(keys[i]);
                    let name = if keys[i].starts_with("nation:") { t("The nation itself", "O próprio país").to_string() } else { app.project.name(keys[i]) };
                    if theme::check(ui, &mut on, false, RichText::new(name).size(14.0)).changed() {
                        if on { w.keys.insert(keys[i].clone()) } else { w.keys.remove(keys[i]) };
                    }
                });
            });
            if let Some(on) = toggled {
                for k in &keys {
                    if on { w.keys.insert((*k).clone()) } else { w.keys.remove(*k) };
                }
            }
        }
    });
    theme::card(ui, |ui| {
        let missing = match () {
            _ if w.label.trim().is_empty() => Some(t("the pack needs a name", "o pacote precisa de um nome")),
            _ if w.keys.is_empty() => Some(t("choose the files", "escolha os arquivos")),
            _ => None,
        };
        (save, gave_up) = ui.with_layout(Layout::left_to_right(Align::Min), |ui| buttons(ui, t("Save the pack…", "Gravar o pacote…"), missing, lang)).inner;
    });
    if save {
        let json = exchange::export_pack(&app.project, &w.keys, w.label.trim(), w.era.trim());
        app.save_as(&format!("{}.json", json.get("id").str().unwrap_or("pack")), &json);
    }
    if gave_up {
        app.page = Page::Home;
    } else {
        app.pack = Some(w);
    }
}
