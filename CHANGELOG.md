# Changelog

What changed in each version of the Competition Hub, the newest first. Each one has its zip on the [releases page](https://github.com/CM0102-Rust/Competition-Hub/releases).

A problem somebody reported says who did, how it showed and what was done. *Found by us* is what came up in our own tests. The reports are from [the topic on the Champman 01/02 forum](https://champman0102.co.uk/viewtopic.php?t=11274).

Unless a line says otherwise, a change in the rules is for a new career: careers in progress keep the rules they started with.

## 1.0.11 (1 January 2027)

**Found with the database sent by Marino Stuparich** (1 January 2027), who added the leagues of Jamaica, El Salvador, Panama and Nicaragua

- **A country of the catalogue did not use the divisions of a database that calls them something else**, such as "Liga Panameña de Fútbol" for "Panamanian First Division". It was so in the October 2026 update too, in Egypt, South Korea, Saudi Arabia and Tunisia.
  - *Why:* the editor looked for each division by its name. Without it, it made a new league beside the one of the database, and the game filled it with the most reputed clubs of the country.
  - *Now:* the division of the catalogue takes the one at the same level of the country in the database, and keeps its name. Add the country again with the editor; in a new career.
- **A division added under a league with two halves, such as the Nicaraguan second division, could not be saved**: "Down from here: 4. Up from ...: 2. The numbers have to match."
  - *Why:* the editor wrote the number of clubs that go down in two places, and they were added up.
  - *Now:* it is written once, where the league decides who goes. The clubs that change places between two divisions can also be set in leagues that end in a championship and a relegation group, as Denmark's and Greece's, and between the Mexican second and third divisions.

**Found by us**, in ten seasons with the same database

- **"Error: world_cup..cpp 1110" in November 2029, in a career that starts in 2026.**
  - *Why:* the game makes the World Cup of 2030 in the first summer of the career, and its list of hosts only got to 2030 in the next January. With no host, it kept two places for nobody, and the last nation to qualify found no room.
  - *Now:* the list of hosts begins in the year of the career. A career in progress puts itself right when the next nation qualifies.
- **Short names of leagues cut in the middle of the country**, in the news: "Rican First Division", "Zealand First Division", "and Tobago First Division".
  - *Now:* "Puerto Rican First Div.", "New Zealand First Div.", "Trinidad First Division", and so on in 23 countries of the catalogue. For a country you already have: **Bring it up to date**, in the first page of the editor, and a new career.

## 1.0.10 (1 January 2027)

**Found by us**

- **The button that fits a country to the clubs of the database could leave files that did not save.** Found while making the 23 countries of a list sent by Marino Stuparich (1 January 2027): Egypt and Morocco in the original database, and eight other countries of the catalogue.
  - *Why:* the division got the clubs that were left, sometimes fewer than the places its rules give (promoted, relegated, play-offs), and the editor refused to save.
  - *Now:* a lower division that does not fit so few clubs is turned off, and a first division is played by its table alone.
- **A country that did not appear in the game after that button**, such as Libya, Sudan, Zambia and DR Congo in the original database, or whose second division was not played, such as Algeria's. Found in the same test.
  - *Why:* in a league played in groups, the button changed the first group only. The game adds up the clubs of every group, found too few, and left the division out. The editor counted another way and said that all was right.
  - *Now:* the button sets every group, and the editor counts as the game does. With too few clubs for the groups of a first division (Madagascar), they all play in one table. Use the button again in a country that did not appear.
- **A third division played in the place of the second one** when the database has clubs for one of them only, as in Uruguay.
  - *Why:* below the first division, the game filled the others by the order of their names.
  - *Now:* it fills them from the top down. In a new career.

## 1.0.9 (31 December 2026)

**Reported**

- **A new country with 10 or 12 clubs in each division, whatever its real format**, such as Algeria. Reported by Marino Stuparich (31 December, [topic](https://champman0102.co.uk/viewtopic.php?t=11274)).
  - *Why:* a country made "From zero" shares the clubs of your database in one or two divisions of 12 at the most, and the editor did not say that it was a suggestion. It is also where a country starts when the "catalogo" folder is not beside the editor.
  - *Now:* the page says whose numbers they are, points to the real format in the catalogue (Algeria: 16 clubs, three down), and tells when the catalogue was not found.

- **The titles of the national teams one year ahead**, with a database of another year: Greece champions of Europe in 2005. Reported by Alan_v2 ([31 December](https://champman0102.co.uk/viewtopic.php?p=176875#p176875)).
  - *Why:* "Year the career starts in" moves the history as NickPatcher does, and NickPatcher moves the national teams' one year more than the clubs'. That is right for the databases made for it, and wrong for one with the same years in both.
  - *Now:* the game looks at the World Cups of the database and uses the one that puts them in their real years. A database that already took the year off stays right: nothing has to be changed. In a new career.
- **A super cup with the wrong clubs** when the rule "Champion of both" was inside the line of the second champion. Reported by Alan_v2 ([31 December](https://champman0102.co.uk/viewtopic.php?p=176875#p176875)), in the Austrian Super Cup.
  - *Why:* with that rule inside it, the whole line was only read when one club had won both. With two champions, the winner of the cup was left out and another club took the place.
  - *Now:* it works inside the line or in a line of its own.
- **A promoted club taken for one of the first of the division above.** Reported by Alan_v2 (the same post): with "1st to 4th of the Bundesliga" entering the Austrian Cup later, FC Tirol, champions of the second division, were the "1st".
  - *Why:* the game looked at the division of today and at the place of last season, whatever division that place was in.
  - *Now:* the clubs that came up have the last places of the division, and the ones that came down the first. It also holds for a club from a level that is not played, which has no place at all and was going in before the champion.

**New in the editor**

- **Bring from another competition**: who enters, the stages, the calendar or the rules of a competition in the place of another one's. The leagues and cups of its country become the ones of yours: "Champion: English Premier Division" is "Champion: Bundesliga" in Austria. What your country has nothing like stays out, and the editor says how many lines. Asked for by Alan_v2 ([31 December](https://champman0102.co.uk/viewtopic.php?p=176875#p176875)).

**Found by us**

- **A second team in the division of its first one**, in the countries of the catalogue the original game never had: Ludogorets Razgrad II came up to play beside Ludogorets Razgrad.
  - *Why:* the rule that keeps a second team below asked for a list of them in the file of the country, and those files have none.
  - *Now:* the name tells whose second team a club is, and the rule holds in every country. A file may turn it off (`b_teams`).
- **A second team in the same cup as its first one**, when its name has a hyphen: FC Gomel-2 in the cup of Belarus, FC Orenburg-2 in the one of Russia.
  - *Why:* the game looked for a space before the number.
  - *Now:* "Gomel-2" is read as "Gomel 2" is.
- **The Brazilian under-20 league played by senior clubs**, with a database that has no under-20 teams, such as the original one: Série D clubs left their division to fill it.
  - *Why:* a league short of clubs took them from the lowest division of the country.
  - *Now:* a league of youth teams is not played when the database has none of its teams.
- **The wrong club in a cup that waits for the winner of another one**, in some years: the Copa Verde of 2001 took Paysandu in the place of the winners of the Copa Norte. It could also happen in the Super Cup of Paraguay and in the Trofeo de Campeones of Argentina.
  - *Why:* each match goes to the nearest day of its week, and in about one year in six that took the last match past the day on which the other cup is set up.
  - *Now:* the dates of the catalogue leave room for it. The days of 2026 and 2027 are the same.

## 1.0.8 (31 December 2026)

**Reported**

- **A champion after three matches in the Nicaraguan second division.** Reported by Marino Stuparich ([31 December](https://champman0102.co.uk/viewtopic.php?p=176801#p176801)).
  - *How it showed:* "Nicaraguan Second Division (stage 0) could not be played; the table decides it", and a champion with five points.
  - *Why:* the file asks for twelve clubs, the database had three or four, and the quarter-finals of eight were cancelled.
  - *Now:* the game only plays complete divisions, and only offers a new country when its first division is complete. A division without its clubs is left out, with no matches and no champion. The editor tells it on its first page, with a button that fits the divisions to the clubs of your database.
- **A knockout with fewer clubs than its bracket** is played by the best ones. Before, it was cancelled and the table decided it.

**Changed**

- **The Intercontinental Cup is one competition**, from August to December, as it really is: the African-Asian-Pacific Cup, the Derby of the Americas, the Challenger Cup and the final. The Derby waits for the final of the Libertadores of that year. The African-Asian-Pacific Cup is no longer a file of its own.
- **The African club cups have a menu of their own**, beside the other continents'.
- **A place left in a cup** no longer goes to a club that is in a continental cup, where the file leaves those out.
- In a file, the name of a stage may go without the one of its round (`labels.alone`), and a stage may wait for the winner of a whole cup.

**Found by us**, while checking the seasons of Brazil

- **A league that chooses its clubs every year took the real ones of 2027 in a career that began before.** Now a list of clubs with a year holds for the season the career begins in, and from then on the league is as it was played.
- **The four regional cups of Brazil** (Nordeste, Norte, Centro-Oeste and Sul-Sudeste) take the clubs of the state championships of the year before, as they really do. They waited for the ones of the same year.

**Found by us**, while putting the files of 201 countries in one career for the reports of Marino Stuparich

- **Countries left out without a word.** A career had room for 92 countries more than the original ones, and the rest were dropped, in the order of their codes: Uruguay, Venezuela and others.
  - *Why:* the game kept the number of a country in half of a byte.
  - *Now:* there is room for 219, more than the catalogue has. The Competitions menu, the transfer windows and the calendar take them all.
- **No suspensions past the 84th new country.** Cards there gave no bans.
  - *Now:* every country has them. A career already saved keeps the numbers its file has, and goes on as it was.
- **"Database.cpp 401"** at the start of a career with nearly every country and the largest database size.

## 1.0.7 (30 December 2026)

**Reported**

- **"Database.cpp 1844" at the start of a career.** Reported by Marino Stuparich ([30 December](https://champman0102.co.uk/viewtopic.php?p=176650#p176650)).
  - *How it showed:* an error box while the career was created, with many countries added in the editor.
  - *Why:* the game could create 23,000 coaches, scouts, physios and managers at most, and they ran out.
  - *Now:* there is one for every place at every club.
- **"network.h 134" and "139".** Reported by Marino Stuparich in the [same post](https://champman0102.co.uk/viewtopic.php?p=176650#p176650).
  - *How it showed:* error boxes one after the other on entering the game, with many countries.
  - *Why:* the Competitions menu did not fit in the space the game keeps for a screen.
  - *Now:* the space grows when a screen needs it.

**Found by us**

- **Under-21 tournaments were played by the senior teams.** Seen while playing the files milo sent, with a European under-21 championship: Portugal had one youngster among 45 players. With an age limit of up to 23, the under-21 teams enter now, and the game calls them up.
- **A cup took the place of another country's.** On the original database, the cup of Bangladesh took India's. On some modern ones, Chile's league cup could take Peru's. Seen when the files of all the countries were put in one career.

## 1.0.6 (30 December 2026)

**Reported**

- **Leagues made in the editor stopped after the first season.** Reported by milo, who sent his files.
  - *How it showed:* some fifty error boxes ("cup.cpp 1214"), and no second season.
  - *Why:* a new league under another one took no part in the promotions and relegations of its country.
  - *Now:* it takes part every year. His 16 leagues were played for two seasons.
- **Stars on loan at very small clubs.** Reported by Marino Stuparich, with a picture of the loans.
  - *How it showed:* with "Computer's clubs lend players they can spare" on, great players went to clubs far below them.
  - *Why:* the option set no minimum for the club that takes the player.
  - *Now:* the club needs 75% of the player's reputation. It can be changed.

**Found by us**, most of it while playing the files of milo

- A copy of Germany's third division made with 1.0.0 kept an extra table in which half of its clubs played nothing.
- A league that does not go with the database closed the game before the first day. It is left out now, with a notice.
- An under-21 tournament could close the game when a team had nobody young enough.
- A cup replay that goes back to the calendar as the last one is decided on penalties.

**New**

- The reputation of every country and club competition can be set in the editor. Left empty, it is the database's.

## 1.0.5 (30 December 2026)

- The champion of a cup with groups that ends in a promotion table is the right one (Pernambuco's first half, in Brazil).
- No notice of a repair when nothing was wrong.
- Norway: second teams that the original database has under another name stay out of the cup.

## 1.0.4 (30 December 2026)

- Every competition of the catalogue was reviewed against the rules of 2026/27, and so was who goes up, down and into each cup.
- The United States from the catalogue no longer close the game on the original database, on 28 July 2001. Every version before this one has the error.
- The Intercontinental Cup and the CONCACAF Champions Cup have their real rules, and the cups of a continent are made in the right order.
- Second teams stay out of the cups and out of the division of their first team, also when only their name tells them apart.
- The game says so and stops when the rules of a career cannot be written or read. It went on, and the career was lost.
- Editor: marks with a key, a warning for a set from an older catalogue ("Bring it up to date"), undo, and checks for leagues and cups that would hang or clash.

## 1.0.3 (29 December 2026)

- Relegated clubs that stayed up when the database had few clubs for the promotion groups. It works in careers in progress too.

## 1.0.2 (29 December 2026)

**Reported**

- **Leagues closed in August.** Reported by Marino Stuparich.
  - *How it showed:* a league made with the rules of a country such as Argentina ended days after its first round, with all its matches played at once ("would not end in time" in `ddraw.log`).
  - *Now:* it is played to the end, also with files already made.

**Found by us**

- A new division under another one exchanged the wrong number of clubs, or was not held.

**New**

- A new country is one page in the editor, and a new competition asks which division it goes under. From ideas of milo.

## 1.0.1 (29 December 2026)

**Reported**

- **The bench of a country did nothing.** Reported by Marino Stuparich, with pictures of the editor.
  - *How it showed:* the bench and the substitutions were changed on the Squad page of a country, and the matches went on with the old numbers.
  - *Why:* the game did not read those fields.
  - *Now:* every competition of the country follows them, except the ones with numbers of their own.

**Found by us**

- The FA Trophy could stop the career with "Cup..cpp 1450", when the third match of a tie was drawn too. The error was in the original game.
- Seven fields that the game never reads are read-only in the editor.

## 1.0.0 (28 December 2026)

- The first release: the game in 64 and 32 bits, the editor of competitions, and a catalogue of 1,107 competitions.
