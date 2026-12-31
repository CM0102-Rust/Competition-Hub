# Known limits

This is a first version. Expect bugs, above all in formats few people have played.

## Before you start

- **A new career for new rules.** A career keeps the rules it began with. Table lines and menus are the exception: they change in a career already going.
- **Test first.** Go on holiday for a season or two with a new format before you build a career on it.
- **Save in more than one slot.**

## What the game cannot do

- The bench has at most 9 places, even where the real rules allow 12.
- A squad has at most 50 players.
- A career has room for 219 countries more than the ones the original game plays. The catalogue has fewer than that.
- A new career with many countries may not open right in a version older than 1.0.8.
- **The files have rules, not clubs.** A competition is played with the clubs of your database. If they are not there, or have other names, the game does not find them.
- Nobody goes down when your database has no clubs in the division below: the relegated ones stay. With the usual databases this happens in most Brazilian state championships.
- Many competitions at once fill the calendar. With several state championships and cups on, matches may fall on the same days: turn on a few at a time.
- **A new country needs its clubs.** The game offers it only when your database has all the clubs of its first division, and plays only the divisions that are complete. The editor says what is missing, and a button fits the divisions to your clubs. With the original 2001 database, about 40 of the 201 countries of the catalogue need it.
- Each catalogue entry lists what is not as in reality. Prize money is often the 2001 figure.
- The European cups are set up when the season of the continent turns over, on 21 June. The champion of a league that ends after that day (Albania, Bulgaria, Montenegro, Ukraine in the catalogue of 2026) enters a year late. The same in Africa for Senegal and Tanzania.
- A reserve side whose first team plays in another country's league is only kept out of a cup where the cup's file names it.

## When something goes wrong

The game checks the competitions it plays and puts right what it can, so that the career goes on. Each repair is a line with the word `mended` in `ddraw.log`, beside the exe. If you see one, please report it: the career went on, but a rule was not followed as written.

Please send: the version, the database, the leagues you chose, the options you turned on, the date in the game, `ddraw.log`, and a save from just before.

## 64 bits

- Printing does not work, and the network game was not tested. For either of them, use the 32-bit exe.
