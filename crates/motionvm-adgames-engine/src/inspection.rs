//! Immutable observations at the engine's completed-frame replay boundary.
//!
//! Fields retain the widths and raw saved bytes used by the replay
//! protocol. Borrowed slices cannot mutate the engine; scalar observations
//! and drawn-object IDs describe the same capture boundary.
//! The `*_fire` fields hold absolute game deadlines under the names the
//! replay's trace prints; the `Game` fields behind them are `*_deadline` and
//! keep the original's comparison and zero rules.

/// Read-only replay observations, independent of mutable runtime structures.
#[derive(Debug)]
pub struct Inspection<'a> {
    /// Legacy IRQ count at `[0x69964]`.
    pub game_ticks: u32,
    /// Last tick consumed by the even-masked animation comparison.
    pub last_animation_tick: u32,
    /// Rational physical time since the modeled AIL reset.
    pub elapsed_time_units: u128,
    /// Location number at `[0x6971C]`.
    pub location: u32,
    /// Case selected by the intro routine `0x3C528`.
    pub intro_case: u32,
    /// Intro case deadline in legacy ticks.
    pub intro_deadline: u32,
    /// Fade level in the inclusive range 0 through 16.
    pub fade: u8,
    /// Whether a blocking continuation owns execution.
    pub blocked: bool,
    /// Current dialogue item number.
    pub dialogue_id: u32,
    /// Current dialogue line cursor.
    pub dialogue_line: usize,
    /// Raw saved dialogue lock byte at flag offset `0x11`.
    pub dialogue_lock: u8,
    /// Signed cursor DWORD at `[0x32F8C]`.
    pub cursor: i32,
    /// Opening-form phase in routine `0x1A6E8`.
    pub opening: u8,
    /// Account-holder name bytes retained by the runtime string.
    pub name_bytes: &'a [u8],
    /// Player object base selected by the actor choice.
    pub actor_base: i32,
    /// Logical mouse coordinates in the 320 by 200 display.
    pub mouse: [i32; 2],
    /// Account balance at `[0x69110]`.
    pub money: i32,
    /// Raw ATM phase at flag offset `0x23`.
    pub atm_phase: u8,
    /// Raw ATM submission count at flag offset `0x22`.
    pub atm_submissions: u8,
    /// Room-local scheduled-scene deadline at `[0x697E6]`.
    pub scene_fire: u32,
    /// Room-change deadline at `[0x697C2]`.
    pub walk_fire: u32,
    /// Arrival-pose deadline at `[0x697BE]`.
    pub arrive_fire: u32,
    /// Actor-swap deadline at `[0x697AE]`.
    pub swap_fire: u32,
    /// Hit-test result at the current mouse position.
    pub hotspot: i32,
    /// Whether the modal inventory owns its frozen scene.
    pub inventory_open: bool,
    /// Active modal-page index, if any.
    pub modal_page: Option<u32>,
    /// Whether the digital sample still has source frames to consume.
    pub voc_playing: bool,
    /// Main-loop exit flag at `[0x69724]`.
    pub quit: bool,
    /// Whether the exit sequence has completed.
    pub exit_complete: bool,
    /// Modeled BIOS tick counter, independent of the game IRQ count.
    pub bios_ticks: u32,
    /// Active launcher-table index from `0x1AF28`, if a child runs.
    pub child: Option<u8>,
    /// External BIOS low byte sampled at child construction, including
    /// MEMORY `0x124C2..0x124CA`; present only while the child runs.
    pub child_seed: Option<u8>,
    /// Active child's IRQ counter, if a child runs.
    pub child_ticks: Option<u32>,
    /// Most recent child return code.
    pub child_result: Option<i32>,
    /// Complete saved flag bytes, without normalization.
    pub flags: &'a [u8; crate::flags::LEN],
    /// Complete raw inventory bytes at `D[697EC]`, including disabled items.
    pub inventory: &'a [u8; 107],
    /// Current frame indices for the 110 objects.
    pub frames: &'a [u16; 110],
    /// Drawn-object IDs in ascending object-index order.
    pub drawn: Vec<i32>,
}
