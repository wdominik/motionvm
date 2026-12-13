//! Indices into the original cursor-enable bytes at `D[697EC + id]`.
//!
//! Item names follow the shipping descriptions at `0x10F14` and the rooms
//! that hand the items out. These constants index raw bytes, including non-item
//! cursors; values retain the original zero/nonzero or exact-one comparisons.

/// `D[697F7]`: Candle inventory enable byte.
pub(crate) const CANDLE: usize = 0xB;

/// `D[697F8]`: Wax inventory enable byte.
pub(crate) const WAX: usize = 0xC;

/// `D[697F9]`: Painted brush inventory enable byte.
pub(crate) const PAINTED_BRUSH: usize = 0xD;

/// `D[697FB]`: Large gear inventory enable byte.
pub(crate) const LARGE_GEAR: usize = 0xF;

/// `D[697FC]`: Signet ring inventory enable byte.
pub(crate) const SIGNET_RING: usize = 0x10;

/// `D[697FD]`: Guitar cable inventory enable byte.
pub(crate) const GUITAR_CABLE: usize = 0x11;

/// `D[697FE]`: Unsigned photo inventory enable byte.
pub(crate) const UNSIGNED_PHOTO: usize = 0x12;

/// `D[697FF]`: Signed photo inventory enable byte.
pub(crate) const SIGNED_PHOTO: usize = 0x13;

/// `D[69800]`: Light gas inventory enable byte.
pub(crate) const LIGHT_GAS: usize = 0x14;

/// `D[69801]`: Rubber mask inventory enable byte.
pub(crate) const RUBBER_MASK: usize = 0x15;

/// `D[69802]`: Shoe polish inventory enable byte.
pub(crate) const SHOE_POLISH: usize = 0x16;

/// `D[69803]`: Gold tooth inventory enable byte.
pub(crate) const GOLD_TOOTH: usize = 0x17;

/// `D[69805]`: Hammer inventory enable byte.
pub(crate) const HAMMER: usize = 0x19;

/// `D[69807]`: Key inventory enable byte.
pub(crate) const KEY: usize = 0x1B;

/// `D[69808]`: Pendulum inventory enable byte.
pub(crate) const PENDULUM: usize = 0x1C;

/// `D[6980A]`: Sweets inventory enable byte.
pub(crate) const SWEETS: usize = 0x1E;

/// `D[6980B]`: Vladimir glove inventory enable byte.
pub(crate) const VLADIMIR_GLOVE: usize = 0x1F;

/// `D[6980C]`: Bat droppings inventory enable byte.
pub(crate) const BAT_DROPPINGS: usize = 0x20;

/// `D[6980D]`: Dart inventory enable byte.
pub(crate) const DART: usize = 0x21;

/// `D[6980E]`: Toaster inventory enable byte.
pub(crate) const TOASTER: usize = 0x22;

/// `D[69810]`: Wick inventory enable byte.
pub(crate) const WICK: usize = 0x24;

/// `D[69811]`: Sugar cube inventory enable byte.
pub(crate) const SUGAR_CUBE: usize = 0x25;

/// `D[69812]`: Helmet inventory enable byte.
pub(crate) const HELMET: usize = 0x26;

/// `D[69814]`: Coin inventory enable byte.
pub(crate) const COIN: usize = 0x28;

/// `D[69815]`: Popcorn inventory enable byte.
pub(crate) const POPCORN: usize = 0x29;

/// `D[69816]`: Radio inventory enable byte.
pub(crate) const RADIO: usize = 0x2A;

/// `D[69819]`: Castor oil inventory enable byte.
pub(crate) const CASTOR_OIL: usize = 0x2D;

/// `D[6981A]`: Top hat inventory enable byte.
pub(crate) const TOP_HAT: usize = 0x2E;

/// `D[6981B]`: Scissors inventory enable byte.
pub(crate) const SCISSORS: usize = 0x2F;

/// `D[6981D]`: Anti castor oil pill inventory enable byte.
pub(crate) const ANTI_CASTOR_OIL_PILL: usize = 0x31;

/// `D[69821]`: Camera inventory enable byte.
pub(crate) const CAMERA: usize = 0x35;

/// `D[69822]`: Funnel inventory enable byte.
pub(crate) const FUNNEL: usize = 0x36;

/// `D[69823]`: Key impression inventory enable byte.
pub(crate) const KEY_IMPRESSION: usize = 0x37;

/// `D[69826]`: Replacement autograph inventory enable byte.
pub(crate) const REPLACEMENT_AUTOGRAPH: usize = 0x3A;

/// `D[69827]`: Video cassette inventory enable byte.
pub(crate) const VIDEO_CASSETTE: usize = 0x3B;

/// `D[6982A]`: Anti monster potion inventory enable byte.
pub(crate) const ANTI_MONSTER_POTION: usize = 0x3E;

/// `D[6982D]`: Newspaper inventory enable byte.
pub(crate) const NEWSPAPER: usize = 0x41;

/// `D[6982E]`: First photo half inventory enable byte.
pub(crate) const FIRST_PHOTO_HALF: usize = 0x42;

/// `D[6982F]`: Second photo half inventory enable byte.
pub(crate) const SECOND_PHOTO_HALF: usize = 0x43;

/// `D[69830]`: Brain inventory enable byte.
pub(crate) const BRAIN: usize = 0x44;

/// `D[69832]`: Medallion inventory enable byte.
pub(crate) const MEDALLION: usize = 0x46;

/// `D[69833]`: Sugar hand inventory enable byte.
pub(crate) const SUGAR_HAND: usize = 0x47;

/// `D[69835]`: Toy car inventory enable byte.
pub(crate) const TOY_CAR: usize = 0x49;

/// `D[69836]`: Vanessa photo inventory enable byte.
pub(crate) const VANESSA_PHOTO: usize = 0x4A;

/// `D[69837]`: Fish inventory enable byte.
pub(crate) const FISH: usize = 0x4B;

/// `D[69838]`: Frog inventory enable byte.
pub(crate) const FROG: usize = 0x4C;

/// `D[69839]`: Cash inventory enable byte.
pub(crate) const CASH: usize = 0x4D;

/// `D[6983B]`: Anti pepper powder inventory enable byte.
pub(crate) const ANTI_PEPPER_POWDER: usize = 0x4F;

/// `D[6983C]`: Driver's license inventory enable byte.
pub(crate) const DRIVERS_LICENSE: usize = 0x50;

/// `D[6983E]`: Battery inventory enable byte.
pub(crate) const BATTERY: usize = 0x52;

/// `D[69840]`: Special sequence cursor enable byte used by intro, chapter,
/// quit, and room sequences.
pub(crate) const SEQUENCE_CURSOR: usize = 0x54;
