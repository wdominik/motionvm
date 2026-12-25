//! Where the song is: the count of rows and the level the music driver
//! keeps, which the program asks for where it waits for a song to fade or
//! to end.
//!
//! The driver is a file of the game's, `MUSADL.DRV`, and runs in the
//! timer's interrupt; what it plays is the host's to render. What the
//! program does may not hang on that, so the driver's own count runs here
//! beside it, by the program's clock: its tick (`0xa71` of the file) as far
//! as it moves the row, the pass and the level, and none of the registers
//! it writes. Offsets here are the driver file's.

/// The channels of a song.
const CHANNELS: usize = 9;
/// Cycles of the timer chip to a millisecond, as the driver's fade has it
/// (`0x42b`).
const MILLISECOND: u32 = 0x4A9;
/// The level at full, with its fraction byte.
const FULL: i32 = 0x100 << 8;

/// One channel's place in its stream.
#[derive(Debug, Clone, Copy, Default)]
struct Channel {
    /// Where its next event lies in the song's bytes; 0 once it has ended.
    at: usize,
    /// The row that event falls on.
    next_row: u16,
    /// Whether its key is down.
    key: bool,
    /// Whether the frequency word last written has the key's bit.
    held: bool,
}

/// What an event leaves of the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// The row goes on with the next channel.
    On,
    /// The song is over at once: the channel ended with its key down.
    Cut,
}

/// The driver's count.
#[derive(Debug, Default)]
pub(crate) struct SongClock {
    /// The song's `PLX` section.
    song: Vec<u8>,
    /// The pass that plays, 0 for none (`[26Ah]`), and the count asked for
    /// (`[26Ch]`): the song begins again while the pass is not above it.
    pass: u16,
    last_pass: u16,
    /// The row (`[26Eh]`) and the ticks left to the next one.
    row: u16,
    countdown: i16,
    /// The ticks a row lasts and the cycles a tick does (`[270h]`).
    ticks_per_row: u8,
    period: u16,
    channels: [Channel; CHANNELS],
    /// The level with its fraction byte (`[27Fh]`, `[280h]`) and what a
    /// tick adds to it (`[272h]`).
    level: i32,
    step: i32,
    /// The cycles gone by since the last tick.
    due: u32,
}

impl SongClock {
    /// `SetSong` (`0x2f9`): the song that plays is stopped and the next
    /// one named.
    pub(crate) fn set(&mut self, song: Vec<u8>) {
        if self.pass != 0 {
            self.stop();
        }
        self.song = song;
    }

    /// `Play(count)` (`0x470`): the song from its first row at full level,
    /// `count` times more, `FFFFh` without end. Nothing for a song that is
    /// none.
    pub(crate) fn play(&mut self, count: u16) {
        if self.song.len() < 0x19 || !self.song.starts_with(b"PLX\0") {
            return;
        }
        self.pass = 1;
        self.last_pass = count;
        self.level = FULL;
        self.step = 0;
        self.due = 0;
        self.prime();
    }

    /// `Stop` (`0x4c9`): no song plays and every key is up.
    pub(crate) fn stop(&mut self) {
        self.pass = 0;
        self.step = 0;
        for channel in &mut self.channels {
            channel.key = false;
        }
    }

    /// `FadeOut(ms)` (`0x3e2`): the level falls to zero over `ms`
    /// milliseconds, by a step a tick that the period of now gives. Two
    /// ticks or less are over at once; a fade too long for the division
    /// falls by the least there is. Nothing without a song that plays, or
    /// with one that is silent already.
    pub(crate) fn fade_out(&mut self, ms: u16) {
        let level = self.level >> 8;
        if self.pass == 0 || level == 0 {
            return; // 0x3fe
        }
        self.level = level.min(0x100) << 8;
        let cycles = MILLISECOND * u32::from(ms);
        let ticks = if cycles >> 16 >= u32::from(self.period) {
            None
        } else {
            u16::try_from(cycles / u32::from(self.period.max(1))).ok()
        };
        self.step = match ticks {
            Some(0..=2) => {
                self.level = 0; // 0x44d
                -0x8000
            }
            Some(ticks @ 3..=0x8000) => -(0x1_0000 / i32::from(ticks)),
            _ => -1, // 0x444
        };
    }

    /// The pass that plays, 0 for none: the driver's entry behind
    /// `1188h:032Dh`.
    pub(crate) fn pass(&self) -> u16 {
        self.pass
    }

    /// The level, 0 to `100h`: the driver's entry behind `1188h:0319h`.
    pub(crate) fn level(&self) -> u16 {
        u16::try_from(self.level >> 8).unwrap_or(0)
    }

    /// Lets `cycles` of the timer chip go by.
    pub(crate) fn advance(&mut self, cycles: u16) {
        if self.pass == 0 {
            return;
        }
        self.due += u32::from(cycles);
        while self.pass != 0 && self.due >= u32::from(self.period) {
            self.due -= u32::from(self.period);
            self.tick();
        }
    }

    /// The cycles a tick lasts now.
    #[cfg(test)]
    pub(crate) fn period(&self) -> u16 {
        self.period
    }

    /// `0xcb4`: the song from its head.
    fn prime(&mut self) {
        self.ticks_per_row = self.song[4];
        self.period = self.word(5).unwrap_or(0).max(0x200); // 0xd29
        self.countdown = i16::from(self.ticks_per_row) - 1;
        self.row = 0;
        for i in 0..CHANNELS {
            self.channels[i].at = usize::from(self.word(7 + 2 * i).unwrap_or(0));
            self.channels[i].next_row = 0;
        }
    }

    /// The word at `at` of the song.
    fn word(&self, at: usize) -> Option<u16> {
        let bytes = self.song.get(at..at + 2)?;
        Some(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// One tick of the driver (`0xa71`).
    pub(crate) fn tick(&mut self) {
        if self.pass == 0 {
            return;
        }
        self.countdown -= 1;
        if self.countdown < 0 {
            self.countdown += i16::from(self.ticks_per_row);
            while !self.row() {
                // 0xb26: the song is over, and begins again in the same
                // tick where another pass is wanted.
                if self.pass > self.last_pass {
                    self.pass = 0;
                    return;
                }
                self.pass = self.pass.saturating_add(1);
                self.prime();
            }
        }
        if self.step != 0 {
            // 0xb77: past either end the fade is over.
            self.level += self.step;
            if !(0..0x100).contains(&(self.level >> 8)) {
                self.level = (self.level & 0xFF) | if self.level < 0 { 0 } else { FULL };
                self.step = 0;
            }
        }
    }

    /// `0xab7`–`0xb1a`: one event of each channel that is due, from the
    /// last channel down. `false` where the song is over: no channel was
    /// left, or one ended with its key down.
    fn row(&mut self) -> bool {
        let mut counted = false;
        for i in (0..CHANNELS).rev() {
            if self.channels[i].at == 0 {
                continue;
            }
            counted = true;
            if self.channels[i].next_row <= self.row && self.event(i) == Fate::Cut {
                return false;
            }
        }
        if !counted {
            return false;
        }
        let (row, wrapped) = self.row.overflowing_add(1);
        self.row = row;
        !wrapped
    }

    /// One event of a channel's stream (`0x890`).
    fn event(&mut self, i: usize) -> Fate {
        match self.read(i) {
            Some(delay) => {
                let next = self.channels[i].next_row.wrapping_add(u16::from(delay));
                self.channels[i].next_row = next;
                Fate::On
            }
            // 0x868: the stream is over.
            None => {
                let channel = &mut self.channels[i];
                channel.at = 0;
                channel.next_row = 0;
                if std::mem::take(&mut channel.key) {
                    Fate::Cut
                } else {
                    Fate::On
                }
            }
        }
    }

    /// Reads an event: a byte of flags, what each of them brings, and the
    /// rows to the next, which is the answer. `None` at the stream's end.
    fn read(&mut self, i: usize) -> Option<u8> {
        let flags = self.next(i).filter(|&flags| flags != 0)?;
        if flags == 0x80 {
            return self.next(i);
        }
        if flags & 1 != 0 {
            self.next_word(i)?; // the instrument
        }
        if flags & 2 != 0 {
            self.next(i)?; // the volume
        }
        if flags & 4 != 0 {
            self.channels[i].key = false; // 0x97a
        }
        if flags & 0x38 != 0 {
            // 0x9a5: a key that is down stays down.
            let down = self.channels[i].key || flags & 0x20 != 0;
            let held = if flags & 8 != 0 {
                self.next(i)?; // the note: its word has no key's bit
                false
            } else if flags & 0x10 != 0 {
                self.next_word(i)? & 0x2000 != 0
            } else {
                self.channels[i].held
            };
            self.channels[i].held = held || down;
            self.channels[i].key = held || down;
        }
        match flags & 0xC0 {
            0 => {}
            0x40 => self.period = self.next_word(i)?.max(0x200),
            _ => return None, // 0xa6f
        }
        self.next(i)
    }

    /// The next byte of a channel's stream.
    fn next(&mut self, i: usize) -> Option<u8> {
        let byte = self.song.get(self.channels[i].at).copied()?;
        self.channels[i].at += 1;
        Some(byte)
    }

    /// The next word of a channel's stream.
    fn next_word(&mut self, i: usize) -> Option<u16> {
        let word = self.word(self.channels[i].at)?;
        self.channels[i].at += 2;
        Some(word)
    }
}

#[cfg(test)]
mod tests {
    use super::SongClock;

    /// A song of one channel: `speed` ticks a row at a period of `1662h`,
    /// with these events.
    fn song(speed: u8, events: &[u8]) -> Vec<u8> {
        let mut bytes = b"PLX\0".to_vec();
        bytes.push(speed);
        bytes.extend(0x1662u16.to_le_bytes());
        bytes.extend(0x19u16.to_le_bytes());
        bytes.resize(0x19, 0);
        bytes.extend(events);
        bytes
    }

    /// The ticks a song plays, up to `most`.
    fn ticks(song: Vec<u8>, count: u16, most: u32) -> u32 {
        let mut clock = SongClock::default();
        clock.set(song);
        clock.play(count);
        (0..most)
            .find(|_| {
                clock.tick();
                clock.pass() == 0
            })
            .map_or(most, |n| n + 1)
    }

    /// A song is over the row after its last event, and at once where the
    /// channel ends with its key down; asked for once more it plays twice.
    #[test]
    fn a_song_ends_a_row_after_its_last_event() {
        // A note for two rows, its key let go, and the end a row on.
        let quiet = song(3, &[0x28, 0x10, 2, 4, 1, 0]);
        // The end's row counts: rows 0 to 3, and the end is seen on row 4.
        assert_eq!(ticks(quiet.clone(), 0, 100), 3 * 5);
        assert_eq!(ticks(quiet.clone(), 1, 100), 3 * 9);
        assert_eq!(ticks(quiet, 0xFFFF, 100), 100, "without end");
        let held = song(3, &[0x28, 0x10, 2, 0]);
        assert_eq!(ticks(held, 0, 100), 3 * 3);
    }

    /// 500 milliseconds are 104 ticks of a period of `1662h`, and the
    /// level is zero after them; a fade of nothing is over at once.
    #[test]
    fn a_fade_falls_to_zero_in_its_time() {
        let mut clock = SongClock::default();
        clock.set(song(3, &[0x80, 200, 0x80, 200, 0]));
        clock.play(0xFFFF);
        assert_eq!(clock.level(), 0x100);
        clock.fade_out(500);
        let mut n = 0;
        while clock.level() > 0 {
            clock.tick();
            n += 1;
        }
        assert_eq!(n, 104);
        assert_ne!(clock.pass(), 0, "the song plays on");
        clock.play(0xFFFF);
        clock.fade_out(0);
        assert_eq!(clock.level(), 0);
    }

    /// A tempo event sets the period, and the ticks come by the cycles.
    #[test]
    fn a_tempo_event_moves_the_period() {
        let mut clock = SongClock::default();
        clock.set(song(1, &[0x40, 0, 0x20, 200, 0]));
        clock.play(0);
        clock.advance(0x1661);
        assert_eq!(clock.period(), 0x1662);
        clock.advance(1);
        assert_eq!(clock.period(), 0x2000);
    }

    /// What is no song does not play.
    #[test]
    fn a_block_that_is_no_song_does_not_play() {
        let mut clock = SongClock::default();
        for bytes in [Vec::new(), b"PLX\0".to_vec(), vec![0; 0x40]] {
            clock.set(bytes);
            clock.play(0);
            assert_eq!(clock.pass(), 0);
        }
    }
}
