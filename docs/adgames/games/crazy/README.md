[← Documentation index](../../README.md)

# Crazy Circus

*Crazy Circus (1995) — `CRAZY.EXE`, measured over the shipped files ([conventions](../../README.md#addresses)).*

*Crazy Circus* is a German-language point-and-click adventure with spoken
dialogue and [eight minigames](children/README.md). The player chooses a
cursor (`such dir 'nen cursor aus...`), examines objects and talks to people.
`READ.ME` describes mouse control, the inventory, saving and loading, speech
and text speed. The game credits the Sparkasse (`präsentiert von der
sparkasse`).

## The CD release

The CD's `CRAZY-CD` folder holds the complete game. It includes the 32-bit
`CRAZY.EXE`, the DOS/4G extender, resource archives, fonts, eight small-game
directories and `SETUP.EXE`. Setup also mentions an audio track, a `DEKODER`
directory and a `DEMO` launcher, all absent from this folder.

`SETUP.EXE` identifies itself as `Crazy CircusCD-Rom Setup` and carries the
notice `(C) 1995 ad games`. The game carries `copyright 1995 by ad games`
and names the commissioning publisher in the line
`im auftrag des deutschen sparkassenverlages`.
Both executables give the company as `ad games gmbh`
and its address as `kaistraße 3`, `40221 düsseldorf` in CP437.

## Starting the game

`SETUP.EXE` writes the sound card parameters to `SOUND.INI`. Without that
configuration `CRAZY.EXE` refuses to start (`Please run SETUP.EXE`).
The German `READ.ME` names the game *Crazy Circus* and tells the player to
switch to the CD-ROM drive and type `CRAZY`. The mouse handles play, with
[keyboard shortcuts](../../formats/configuration-and-saves.md) for common
commands.

Both executables have the installation directory `c:\crazy-cd` built in.
The path strings include `C:\CRAZY-CD\SOUND.INI`, `C:\CRAZY-CD\SAVED.FIL`
and the format `c:\crazy-cd\%s`.

## Credits

In `CRAZY.EXE` the credits form one packed string. Each label runs straight
into the names that follow it. The spellings below use CP437.

| Label | Names |
| --- | --- |
| `story:` | philip vorhauer, axel rathgeber |
| `animationen:` | axel rathgeber, markus mayer, peter rosellen, peter schaaff, otto müller |
| `backgrounds:` | volkmar baldauf, michael detert, thomas heinrich, peter jerz, peter schaaff |
| `programmierung:` | oliver brodhage, cristian golumbovici, dan golumbovici, armin boecker, jochen hofmeier, dieter ahrweiler |
| `texte:` | philip vorhauer |
| `art-direction:` | axel rathgeber |
| `music and sounds:` | david music productions |
| `produktion:` | robert köster |
| `präsentiert von der` | sparkasse |
| `additional guitar solo by` | olli b. |

A nearby string credits `sichtbare stimme - oliver brodhage`.

## Sources

- `CRAZY.EXE`: the credits, the commission, the company and its address,
  the installation paths.
- `SETUP.EXE`: its notice and the year, the company, and the audio track,
  `DEKODER` directory and `DEMO` launcher it mentions.
- `READ.ME`: the controls, saving and loading, speech and text speed.

Every entry is quoted as these files spell it; none comes from a published
record.

## See also

- [Files](files.md) — the contents of the game directory
- [Story and controls](story.md) — the two protagonists and their investigation
- [Engine overview](../../engine/overview.md) — the executable and its interfaces
- [Game logic](../../engine/logic.md) — the division between code and data
- [Audio](../../formats/audio.md) — the files behind the spoken dialogue
