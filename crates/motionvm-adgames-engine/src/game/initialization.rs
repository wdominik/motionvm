//! Game construction and original startup defaults.

use super::{Game, SubtitleChannel};
use crate::audio::SharedMixer;
use crate::data::GameData;
use crate::data::font::FontSlot;
use crate::error::Result;
use crate::flags;
use crate::overlay::{
    Hotspot, LocObject, Overlay, SLOTS, SpriteType, WalkRec, load_hotspots, load_objects,
    load_types, load_walk,
};
use motionvm_adgames_formats::gtl::{FmTables, Gtl};

impl Game {
    /// Initialize resources and state with an existing software audio source.
    pub fn new(
        data: GameData,
        mixer: SharedMixer,
        after_select: u32,
        skip_intro: bool,
    ) -> Result<Self> {
        let resources = InitialResources::load(&data, &mixer)?;
        Ok(resources.into_game(data, mixer, after_select, skip_intro))
    }
}

/// Loaded tables and startup values before ownership moves into the runtime.
struct InitialResources {
    board: crate::board::State,
    overlay: Overlay,
    hotspots: Vec<[Hotspot; SLOTS]>,
    types: Vec<SpriteType>,
    objects: Vec<[LocObject; crate::overlay::OBJ_PER_LOC]>,
    walk: Vec<WalkRec>,
    channels: [SubtitleChannel; 4],
    fonts: [FontSlot; 4],
    flags: [u8; flags::LEN],
    save_labels: crate::save_menu::SlotLabels,
    room11_action_actor: i32,
}

impl InitialResources {
    fn load(data: &GameData, mixer: &SharedMixer) -> Result<Self> {
        let overlay = Overlay::load(&data.exe)?;
        let hotspots = load_hotspots(&data.exe)?;
        let types = load_types(&data.exe)?;
        let objects = load_objects(&data.exe)?;
        let walk = load_walk(&data.exe)?;
        let fonts =
            std::array::from_fn(|index| FontSlot::original(index, data.fonts[index].clone()));
        let save_labels = crate::save_menu::SlotLabels::original(&data.exe)?;
        let mut flags = [0u8; flags::LEN];
        flags::set_dword(&mut flags, flags::SOUND_MODE, data.sound_ini.sound); // D[68ED2]
        flags::set_dword(&mut flags, flags::SPEECH_MODE, data.sound_ini.speech); // D[68ED6]
        flags[flags::TEXT_SPEED] = 3; // [0x68EDE] text speed default (`0x189D6`)
        flags[flags::CHAPTER] = 1; // [0x68EE0] city index; boot `0x189DD` writes 1
        crate::board::initialize(&mut flags);
        let board = crate::board::State::load(&data.exe)?;
        {
            let mut m = mixer
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            m.music_enabled = flags[flags::SOUND_MODE] >= 2;
            m.speech_enabled = flags[flags::SPEECH_MODE] != 0;
            match fm_setup(data) {
                Ok(setup) => m.fm_setup = Some(setup),
                Err(error) => m.music_off = Some(error.to_string()),
            }
        }
        // 13BB5..13BF7 initializes every channel before loading the scene.
        let channels = std::array::from_fn(|_| SubtitleChannel {
            color: 13,
            cardinal_outline: 9,
            diagonal_outline: 1,
            seed: 0x48,
            wrap: 0x13F,
            centered: 1,
            ..SubtitleChannel::default()
        });
        let [room11_action_actor] = data.exe.va_dwords::<1>(0x865F4)?;
        Ok(Self {
            board,
            overlay,
            hotspots,
            types,
            objects,
            walk,
            channels,
            fonts,
            flags,
            save_labels,
            room11_action_actor,
        })
    }

    // Every field remains explicit; loading and mixer side effects precede construction.
    fn into_game(
        self,
        data: GameData,
        mixer: SharedMixer,
        after_select: u32,
        skip_intro: bool,
    ) -> Game {
        Game {
            data,
            clock: Default::default(),
            presentation: Default::default(),
            scene: super::objects::SceneObjects::new(
                self.overlay,
                self.hotspots,
                self.types,
                self.objects,
            ),
            actors: super::rooms::Actors::new(self.walk),
            room: super::world::RoomState::new(self.room11_action_actor, self.board),
            subtitles: crate::subtitles::Subtitles::new(self.channels, self.fonts),
            input: Default::default(),
            boot: super::boot::BootState::new(after_select, skip_intro),
            account: Default::default(),
            caller: Default::default(),
            items: Default::default(),
            modals: Default::default(),
            persistence: super::save_call::Persistence::new(self.save_labels),
            child: Default::default(),
            exit: Default::default(),
            flags: self.flags,
            mixer,
            dialogue: Default::default(),
        }
    }
}

/// Driver 9 (`a32sbfm.dll`) loads the GTL with suffix "AD": the instrument
/// bank and the driver's own tables, both read out of the archives.
fn fm_setup(data: &GameData) -> Result<(Gtl, FmTables)> {
    let bank = Gtl::parse(data.files_bytes("sample.ad")?)?;
    let tables = FmTables::from_driver(data.files_bytes("a32sbfm.dll")?)?;
    Ok((bank, tables))
}
