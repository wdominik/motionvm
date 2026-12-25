//! The figures that walk: routines of segment `0316h`, and the one of
//! segment `0248h` that moves a figure along its edge.
//!
//! A walker is an object's record, as segment `02DBh` has it, with more
//! behind it. What the routines here read and store of it:
//!
//! - byte `+2`: bit 0, without which the time does not go by for it; bit
//!   `40h`, set while a facing whose word is above two facings' cels is
//!   shown;
//! - words `+4` and `+6`, its place, and `+0Eh` and `+10h`, its two
//!   scales, which get one value;
//! - byte `+9`, the frame; word `+0Ah`, the cel shown; word `+0Ch`, the
//!   first cel; byte `+12h`, the kind of movement, 1 under way; byte
//!   `+15h`, the frame it stands in, one less than a facing has cels; word
//!   `+16h`, the time left;
//! - the far pointer `+20h`, the next walker of the chain of its layer;
//! - the far pointer `+24h`, its route;
//! - word `+28h`, the id of the node it stands at, `FFFFh` under way;
//! - word `+2Ah`, its layer;
//! - word `+2Ch`, the facing shown times the cels of a facing;
//! - word `+2Eh`, the facing to take at the goal, none where negative.
//!
//! A route is a net of nodes and edges and the state of the walk on it:
//!
//! - word `+0`, the count of nodes; the far pointers `+4` to the nodes and
//!   `+8` to the edges;
//! - the far pointer `+0Ch` to an object's record, whose byte `+14h`
//!   divides the speed;
//! - word `+10h`: 0 standing, 1 at the end of an edge with no way on, 2
//!   under way;
//! - word `+12h`, the edge under way; `+14h`, the node left last; `+16h`,
//!   the goal, a node's index each;
//! - word `+18h`, the speed, negative from an edge's second node to its
//!   first; word `+1Ah`, how far along the edge, zero to `7FFFh`;
//! - words `+1Ch`, `+20h` and `+24h`, the place and the scale of the
//!   node the edge is measured from, each followed (`+1Eh`, `+22h`,
//!   `+26h`) by twice the difference to those of the edge's second node.
//!
//! A node is `10h` bytes: words `+0` and `+2`, its place; `+4`, the scale
//! there; byte `+6`, the layer; word `+8`, its id; `+0Ah`, the first edge
//! of its ring; `+0Ch`, the edge toward the goal, `FFFFh` for none;
//! `+0Eh`, the distance to the goal, `FFFFh` where it is not reached.
//!
//! An edge is `10h` bytes: words `+0` and `+2`, its two nodes; `+4`, the
//! next edge in the ring of the first, and `+6`, in the ring of the
//! second; `+8`, a word that closes it where it is not zero; `+0Ah`, its
//! length; `+0Ch`, zero for an edge walked facing 1 or 3 and anything else
//! for one walked facing 0 or 2; `+0Eh`, the layer a walker on it is in.
//!
//! The room's record, at the far pointer `[33FDh]`, counts its layers in
//! word `+0Ch` and has the far pointer to them at `+18h`; a layer is `14h`
//! bytes, and its far pointer `+10h` is the first walker of its chain,
//! which a null pointer ends. The far pointer `[3405h]` leads to a record
//! whose first far pointer leads to the hotspots, `2Eh` bytes each, and
//! whose word `+6` counts them; of a hotspot's word `+10h` the low twelve
//! bits are an id and the two bits above them a facing.
//!
//! The figure the player leads is the walker at `DS:2248h`, so that byte
//! `[2251h]` is its frame, `[2252h]` its cel, `[2254h]` its first cel,
//! byte `[225Ah]` its kind of movement and byte `[225Dh]` its byte `+15h`;
//! `[2266h]` is its word `+1Eh`.
//!
//! The far pointers `[2E88h]`, `[2E80h]` and `[2E84h]` are the route, the
//! nodes and the edges at work: a routine called far sets them from its
//! walker before it calls one of those that go by them.
//!
//! Two of the routines called far are called from within the segment as
//! well, each time after a `push cs`: `0316h:0D8Bh` at `0x0368A`,
//! `0x03B9C`, `0x03BC2`, `0x03D46` and `0x03E8D`, and `0316h:0A54h` at
//! `0x03EB0`.

use super::Engine;
use super::room::{global, pointer};
use crate::titles::parsec1993::Far;

/// `[2E80h]`: the far pointer to the nodes.
const NODES: u16 = 0x2E80;
/// `[2E84h]`: the far pointer to the edges.
const EDGES: u16 = 0x2E84;
/// `[2E88h]`: the far pointer to the route.
const ROUTE: u16 = 0x2E88;
/// `[33FDh]`: the far pointer to the room's record.
const ROOM: u16 = 0x33FD;
/// `[3405h]`: the far pointer to the record that leads to the hotspots.
const PART: u16 = 0x3405;
/// `DS:2248h`: the walker the player leads.
const PLAYER: u16 = 0x2248;

/// The node `index` of the table at `[2E80h]`; the index is shifted left
/// by 4 in a word (`shl ax, 4`).
fn node(api: &dyn Engine, index: u16) -> Far {
    global(api, NODES).at(index << 4)
}

/// The edge `index` of the table at `[2E84h]`, counted the same way.
fn edge(api: &dyn Engine, index: u16) -> Far {
    global(api, EDGES).at(index << 4)
}

/// The route at `[2E88h]`.
fn route(api: &dyn Engine) -> Far {
    global(api, ROUTE)
}

/// `0x036AE`–`0x036BC` and its five copies: the walker's far pointer
/// `+24h` becomes the route at `[2E88h]`.
pub(super) fn select(api: &mut dyn Engine, walker: Far) {
    let route = pointer(api, walker.at(0x24));
    api.set_word(ROUTE.wrapping_add(2), route.seg);
    api.set_word(ROUTE, route.off);
}

/// `0x036C0`–`0x036DE` and its five copies: the far pointers `+8` and `+4`
/// of the route at `[2E88h]` become the edges at `[2E84h]` and the nodes
/// at `[2E80h]`.
pub(super) fn graph(api: &mut dyn Engine) {
    let route = route(api);
    let edges = pointer(api, route.at(8));
    api.set_word(EDGES.wrapping_add(2), edges.seg);
    api.set_word(EDGES, edges.off);
    let nodes = pointer(api, route.at(4));
    api.set_word(NODES.wrapping_add(2), nodes.seg);
    api.set_word(NODES, nodes.off);
}

/// `0x0316B`–`0x03195`: the index of the node with the id `id`, the last
/// such of the route's count of nodes, or `FFFFh` where none has it.
fn find(api: &mut dyn Engine, id: u16) -> u16 {
    let route = route(api);
    let mut index = api.far_word(route);
    while index != 0 {
        index -= 1;
        let node = node(api, index);
        if api.far_word(node.at(8)) == id {
            return index; // 0x03189
        }
    }
    0xFFFF
}

/// `0x031CC`–`0x03233` and `0x0324C`–`0x032B2`: goes along a chain from
/// the far pointer at `head` to its null end. The first far pointer that
/// is the walker's address, the head or a link `+20h`, takes the walker's
/// own link (`0x031E1`, `0x03283`). Says whether one was.
fn unlink(api: &mut dyn Engine, head: Far, walker: Far) -> bool {
    let mut link = head;
    loop {
        let next = pointer(api, link);
        if next == walker {
            let after = pointer(api, walker.at(0x20));
            api.set_far_word(link.at(2), after.seg);
            api.set_far_word(link, after.off);
            return true;
        }
        if next == Far::NULL {
            return false;
        }
        link = next.at(0x20);
    }
}

/// `0x03196`–`0x032C0`: takes the walker out of the chain it is in.
///
/// The chain of its layer, word `+2Ah`, is gone along first, where the
/// room has more layers than that, unsigned (`0x031B5`); then the chain
/// of every layer from the first on, that one among them again. Nothing
/// is stored where no chain has the walker. A chain that does not end is
/// gone along without end.
pub(super) fn unchain(api: &mut dyn Engine, walker: Far) {
    let room = global(api, ROOM);
    let layer = api.far_word(walker.at(0x2A));
    if api.far_word(room.at(0xC)) > layer {
        let layers = pointer(api, room.at(0x18));
        let own = layers.at(layer.wrapping_mul(0x14)); // 0x031C1
        if unlink(api, own.at(0x10), walker) {
            return;
        }
    }
    let mut layer = pointer(api, room.at(0x18)); // 0x03235
    for _ in 0..api.far_word(room.at(0xC)) {
        if unlink(api, layer.at(0x10), walker) {
            return;
        }
        layer = layer.at(0x14);
    }
}

/// `0x032C1`–`0x0331F`: puts the walker at the head of the chain of its
/// layer, word `+2Ah`: its link `+20h` takes the head, and the head
/// becomes the walker. Nothing happens where the room has no more layers
/// than that, unsigned.
fn chain(api: &mut dyn Engine, walker: Far) {
    let room = global(api, ROOM);
    let layer = api.far_word(walker.at(0x2A));
    if api.far_word(room.at(0xC)) <= layer {
        return;
    }
    let layers = pointer(api, room.at(0x18));
    let head = layers.at(layer.wrapping_mul(0x14)).at(0x10);
    let first = pointer(api, head);
    api.set_far_word(walker.at(0x22), first.seg);
    api.set_far_word(walker.at(0x20), first.off);
    api.set_far_word(head.at(2), walker.seg);
    api.set_far_word(head, walker.off);
}

/// `0x03320`–`0x033BA`: turns the walker.
///
/// A facing has one cel more than the walker's byte `+15h` says, and word
/// `+2Ch` is the facing shown times that. A `pose` from 3 on, signed,
/// asks for the facing `pose` less 3; one below asks for the facing shown
/// (word `+2Ch` divided by the cels of a facing, signed) with its bit 1
/// turned over (`0x0332F`–`0x03345`). Nothing happens where word `+2Ch` is
/// what the facing asked for makes it. Else the walker is drawn with the
/// next picture before and after (`02DBh:000Bh`), the cel `+0Ah` and the
/// first cel `+0Ch` move by the difference of the two words, and, with
/// signed comparisons: a new word above twice the cels of a facing sets
/// bit `40h` of byte `+2` and takes that double off the difference; else
/// an old word above it clears the bit and adds the double.
fn face(api: &mut dyn Engine, walker: Far, pose: u16) {
    let cels = u16::from(api.far_byte(walker.at(0x15))) + 1;
    let mut facing = pose.wrapping_sub(3);
    if facing.cast_signed() < 0 {
        let shown = api.far_word(walker.at(0x2C)).cast_signed();
        facing = shown.wrapping_div(cels.cast_signed()).cast_unsigned() ^ 2; // 0x03340
    }
    let word = facing.wrapping_mul(cels);
    let double = cels << 1;
    if api.far_word(walker.at(0x2C)) == word {
        return; // 0x03368
    }
    api.obj_invalidate(walker); // 0x0336E
    let shown = api.far_word(walker.at(0x2C));
    let mut by = word.wrapping_sub(shown);
    if word.cast_signed() > double.cast_signed() {
        let flags = api.far_byte(walker.at(2));
        api.set_far_byte(walker.at(2), flags | 0x40); // 0x03383
        by = by.wrapping_sub(double);
    } else if shown.cast_signed() > double.cast_signed() {
        let flags = api.far_byte(walker.at(2));
        api.set_far_byte(walker.at(2), flags & 0xBF); // 0x03395
        by = by.wrapping_add(double);
    }
    let cel = api.far_word(walker.at(0xA));
    api.set_far_word(walker.at(0xA), cel.wrapping_add(by));
    let first = api.far_word(walker.at(0xC));
    api.set_far_word(walker.at(0xC), first.wrapping_add(by));
    api.set_far_word(walker.at(0x2C), word);
    api.obj_invalidate(walker); // 0x033AF
}

/// `0x033BB`–`0x0348B`: carries the distance to the goal on from the node
/// `index`, whose own is `distance`.
///
/// It goes around the node's ring of edges from the first, word `+0Ah`.
/// An edge leads to its second node where its first is this one, and to
/// its first in every other case; the next edge is its word `+4` in the
/// one case and `+6` in the other. The node an edge leads to is reached
/// with `distance` plus 10 plus the edge's words `+8` and `+0Ah` or'ed
/// together, and with `FFFFh` where that sum, in a word, is below
/// `distance` (`0x033EB`); the or'ed words from `FFF6h` on, which pass a
/// word's end with the 10 alone, give `distance` plus what they are above
/// `FFF6h`. A node whose word `+0Eh` is above that, unsigned, takes it,
/// takes the edge as its word `+0Ch`, and has the distance carried on from
/// itself in turn: the routine calls itself (`0x03424`, `0x03456`). The
/// round ends back at the first edge, and before that where this node's
/// own distance is no longer `distance` (`0x03483`).
///
/// No call further in carries a distance below this one's, and a node
/// takes a distance only below its own: no node whose call is open has
/// its distance taken from it, so that the round always ends at the first
/// edge, and a node's record is in at most one of the calls open at a
/// time. The calls go as deep as the net has a way of nodes, each taking
/// a distance from the one before: no deeper than the table has records a
/// shifted index tells apart, `1000h`. Each call of the original takes 12
/// bytes of the stack. A ring that does not close is gone around without
/// end.
fn spread(api: &mut dyn Engine, distance: u16, index: u16) {
    let mut way = api.far_word(node(api, index).at(0xA));
    loop {
        let (blocked, length) = (
            api.far_word(edge(api, way).at(8)),
            api.far_word(edge(api, way).at(0xA)),
        );
        let mut reach = (blocked | length).wrapping_add(distance).wrapping_add(0xA);
        if reach < distance {
            reach = 0xFFFF; // 0x033F0
        }
        let first = api.far_word(edge(api, way));
        let (other, ring) = if first == index {
            (api.far_word(edge(api, way).at(2)), 4) // 0x03405
        } else {
            (first, 6) // 0x0343B
        };
        let there = node(api, other);
        if api.far_word(there.at(0xE)) > reach {
            api.set_far_word(there.at(0xE), reach);
            api.set_far_word(there.at(0xC), way);
            spread(api, reach, other);
        }
        way = api.far_word(edge(api, way).at(ring));
        let here = node(api, index); // 0x0346B
        if api.far_word(here.at(0xA)) == way || api.far_word(here.at(0xE)) != distance {
            return;
        }
    }
}

/// `0x03713`–`0x03751` and `0x03837`–`0x03875`: every node of the route's
/// count, from the last to the first, loses its edge toward the goal and
/// its distance (`FFFFh` both); the node `goal` gets the distance zero,
/// and the distances are carried on from it (`0x033BB`).
fn survey(api: &mut dyn Engine, goal: u16) {
    let route = route(api);
    let mut index = api.far_word(route);
    while index != 0 {
        index -= 1;
        let node = node(api, index);
        api.set_far_word(node.at(0xC), 0xFFFF);
        api.set_far_word(node.at(0xE), 0xFFFF);
    }
    let node = node(api, goal);
    api.set_far_word(node.at(0xE), 0);
    spread(api, 0, goal);
}

/// `0x034CC`–`0x03583`: the line of the edge `way` for a walker leaving
/// the node `from`, stored in the route. Answers the edge's second node.
///
/// The line begins at the edge's first node where `from` is its second,
/// and at `from` itself in every other case (`0x034DE`–`0x034E8`): the
/// route's words `+1Ch`, `+20h` and `+24h` take that node's words `+0`,
/// `+2` and `+4`, and `+1Eh`, `+22h` and `+26h` twice what the second
/// node's are more.
fn line(api: &mut dyn Engine, way: u16, from: u16) -> u16 {
    let route = route(api);
    let second = api.far_word(edge(api, way).at(2));
    let begin = if second == from {
        api.far_word(edge(api, way))
    } else {
        from
    };
    for field in [0, 2, 4] {
        let value = api.far_word(node(api, begin).at(field));
        api.set_far_word(route.at(0x1C + 2 * field), value);
    }
    for field in [0, 2, 4] {
        let value = api.far_word(node(api, second).at(field));
        let start = api.far_word(route.at(0x1C + 2 * field));
        api.set_far_word(route.at(0x1E + 2 * field), value.wrapping_sub(start) << 1);
    }
    second
}

/// `0x0348C`–`0x0367B`: sends the walker from the node it is at, the
/// route's word `+14h`, along that node's edge toward the goal. Answers
/// the pose to turn it to, 3 to 6, or zero where it stays.
///
/// The edge, the node's word `+0Ch`, becomes the route's word `+12h`. The
/// walker stays where that is negative or the edge's word `+8` is not
/// zero. Else the edge's line is stored (`0x034CC`), and the speed, word
/// `+18h`: `30000h` divided (`0000h:01E2h`) by the edge's length, word
/// `+0Ah`, times byte `+14h` of the object at the route's far pointer
/// `+0Ch`, the low word of that product with its sign (`0x035A2`–`0x035A4`),
/// and of the quotient its low word. From the edge's second node the
/// speed is negated and the walk begins at `7FFFh`, word `+1Ah`; else at
/// zero. The route's word `+10h` becomes 2 and the walker's word `+28h`
/// `FFFFh`; a walker whose byte `+12h` is not 1 gets it, shows its first
/// cel and has its frame cleared. Where the edge's layer, word `+0Eh`, is
/// not the walker's, the walker changes chains (`0x03196`, `0x032C1`).
///
/// The pose is 3 or 5 for an edge whose word `+0Ch` is not zero: 3 where
/// the line's word `+22h` and the speed differ in sign, 5 else; and 6 or
/// 4 for the others, by word `+1Eh`: 6 where they differ, 4 else.
///
/// A product whose low word is zero leaves the routine it calls dividing
/// by zero.
fn depart(api: &mut dyn Engine, walker: Far) -> u16 {
    let route = route(api);
    let from = api.far_word(route.at(0x14));
    let way = api.far_word(node(api, from).at(0xC));
    api.set_far_word(route.at(0x12), way);
    if way.cast_signed() < 0 || api.far_word(edge(api, way).at(8)) != 0 {
        return 0; // 0x034C7
    }
    let second = line(api, way, from);
    let object = pointer(api, route.at(0xC));
    let delay = u16::from(api.far_byte(object.at(0x14)));
    let product = api.far_word(edge(api, way).at(0xA)).wrapping_mul(delay);
    let sign = if product.cast_signed() < 0 { 0xFFFF } else { 0 };
    let (speed, _) = api.long_divide((0, 3), (product, sign)); // 0x035AB
    api.set_far_word(route.at(0x18), speed);
    if second == from {
        api.set_far_word(route.at(0x18), speed.wrapping_neg()); // 0x035BD
        api.set_far_word(route.at(0x1A), 0x7FFF);
    } else {
        api.set_far_word(route.at(0x1A), 0);
    }
    api.set_far_word(route.at(0x10), 2);
    api.set_far_word(walker.at(0x28), 0xFFFF);
    if api.far_byte(walker.at(0x12)) != 1 {
        api.set_far_byte(walker.at(0x12), 1); // 0x035F3
        let first = api.far_word(walker.at(0xC));
        api.set_far_word(walker.at(0xA), first);
        api.set_far_byte(walker.at(9), 0);
    }
    let layer = api.far_word(edge(api, way).at(0xE));
    if api.far_word(walker.at(0x2A)) != layer {
        unchain(api, walker); // 0x03621
        api.set_far_word(walker.at(0x2A), layer);
        chain(api, walker);
    }
    let speed = api.far_word(route.at(0x18));
    if api.far_word(edge(api, way).at(0xC)) != 0 {
        let against = (api.far_word(route.at(0x22)) ^ speed).cast_signed() < 0;
        if against { 3 } else { 5 }
    } else {
        let against = (api.far_word(route.at(0x1E)) ^ speed).cast_signed() < 0;
        if against { 6 } else { 4 }
    }
}

/// `0316h:051Ch(walker, id, facing)` (`0x0367C`–`0x038CF`): sends the
/// walker to the node with the id `id`, to face `facing` there.
///
/// A pose of the player's figure is ended first (`0316h:0D8Bh`). A walker
/// that stands at that node, by its word `+28h`, is turned to `facing`,
/// and the answer is 2. Else its route is taken up; the answer is zero
/// where no node has the id, with the three far pointers changed and
/// nothing else. Else `facing` is stored as the walker's word `+2Eh`, and
/// the route's word `+10h` decides: 0 and 1 set out (`0x03713`), 2 changes
/// the goal of the walk under way (`0x03793`), and any other value answers
/// zero.
pub(crate) fn walk_to(api: &mut dyn Engine, walker: Far, id: u16, facing: u16) -> u16 {
    api.player_pose_end(); // 0x0368A
    if api.far_word(walker.at(0x28)) == id {
        face(api, walker, facing.wrapping_add(3));
        return 2;
    }
    select(api, walker);
    graph(api);
    let goal = find(api, id);
    if goal.cast_signed() < 0 {
        return 0; // 0x036ED
    }
    api.set_far_word(walker.at(0x2E), facing);
    match api.far_word(route(api).at(0x10)) {
        0 | 1 => set_out(api, walker, goal),
        2 => turn_to(api, walker, goal),
        _ => 0,
    }
}

/// `0x03713`–`0x03790`: the walk of a walker that stands, to the node
/// `goal`. The distances to it are worked out anew (`0x03713`–`0x03751`),
/// it becomes the route's word `+16h`, and the walker is sent off
/// (`0x0348C`). For a pose of 3 to 6 from there — the four words of the
/// table at `0316h:0770h` are one address, `0621h` — the walker is drawn
/// with the next picture and turned to the pose, and the answer is 2;
/// else zero.
fn set_out(api: &mut dyn Engine, walker: Far, goal: u16) -> u16 {
    survey(api, goal);
    let route = route(api);
    api.set_far_word(route.at(0x16), goal);
    let pose = depart(api, walker); // 0x03762
    if !(3..=6).contains(&pose) {
        return 0;
    }
    api.obj_invalidate(walker); // 0x03787
    face(api, walker, pose);
    2
}

/// `0x03793`–`0x038C7`: a new goal, the node `goal`, for a walker under
/// way. Answers 1 where it walks on as it does and 2 where it turns
/// around.
///
/// With the goal the route has in its word `+16h` already it walks on.
/// Else the goal is stored there. Where it is one of the two nodes of the
/// edge under way, both lose their edge toward the goal, their distances
/// kept, and the walker turns around unless it walks toward that node
/// already: toward the first with a negative speed, toward the second
/// with one above zero. For any other goal the distances are worked out
/// anew, and the walker turns around where it walks away from the nearer
/// of the two nodes, unsigned: with a speed that is not negative where
/// the first is nearer, and with one that is not above zero where the
/// first is as far or farther. Turning around negates the speed and
/// turns the walker by pose 2.
fn turn_to(api: &mut dyn Engine, walker: Far, goal: u16) -> u16 {
    let route = route(api);
    if api.far_word(route.at(0x16)) == goal {
        return 1; // 0x0379D
    }
    api.set_far_word(route.at(0x16), goal);
    let way = api.far_word(route.at(0x12));
    let first = api.far_word(edge(api, way));
    let second = api.far_word(edge(api, way).at(2));
    let to_first = if first == goal || second == goal {
        let end = node(api, first);
        api.set_far_word(end.at(0xC), 0xFFFF); // 0x037D5, 0x0380F
        let end = node(api, second);
        api.set_far_word(end.at(0xC), 0xFFFF);
        first == goal
    } else {
        survey(api, goal); // 0x03837
        let near = api.far_word(node(api, first).at(0xE));
        near < api.far_word(node(api, second).at(0xE)) // 0x03898
    };
    let speed = api.far_word(route.at(0x18)).cast_signed();
    let around = if to_first { speed >= 0 } else { speed <= 0 };
    if !around {
        return 1; // 0x038B2
    }
    let speed = api.far_word(route.at(0x18));
    api.set_far_word(route.at(0x18), speed.wrapping_neg()); // 0x038B7
    face(api, walker, 2);
    2
}

/// `0316h:0778h(elapsed)` (`0x038D8`–`0x03B88`): lets the time go by for
/// the room's walkers.
///
/// Nothing happens for zero. Else the chain of every layer of the room's
/// record is gone along, layer by layer, each walker in turn
/// (`0x0391D`–`0x03B55`). The link to the next walker is read after the
/// walker's turn: one that changed chains in it is followed by the
/// walkers of the chain it is in then, in the turn of the layer it came
/// from.
pub(crate) fn advance(api: &mut dyn Engine, elapsed: u16) {
    if elapsed == 0 {
        return;
    }
    let room = global(api, ROOM);
    let mut layer = pointer(api, room.at(0x18));
    for _ in 0..api.far_word(room.at(0xC)) {
        let mut walker = pointer(api, layer.at(0x10));
        while walker != Far::NULL {
            turn(api, walker, elapsed);
            walker = pointer(api, walker.at(0x20)); // 0x03B58
        }
        layer = layer.at(0x14);
    }
}

/// `0x0391D`–`0x03975`: one walker's share of [`advance`].
///
/// Its route becomes the one at `[2E88h]` in every case. A walker without
/// bit 0 of byte `+2` or with a null route is passed over; for the others
/// the nodes and edges are taken up, and the route's word `+10h` decides:
/// 1 ends the walk (`0x03978`), 2 moves the walker (`0x039DC`), and any
/// other value does nothing.
fn turn(api: &mut dyn Engine, walker: Far, elapsed: u16) {
    select(api, walker);
    if api.far_byte(walker.at(2)) & 1 == 0 || route(api) == Far::NULL {
        return;
    }
    graph(api);
    match api.far_word(route(api).at(0x10)) {
        1 => arrive(api, walker),
        2 => move_on(api, walker, elapsed),
        _ => {}
    }
}

/// `0x03978`–`0x039D9`, with `0x03B4C`: ends a walk. The walker is drawn
/// with the next picture; its kind of movement and its time left are
/// cleared, its frame becomes byte `+15h` and its cel the first cel plus
/// that; the route's word `+10h` is cleared. Then it is turned to the
/// facing in its word `+2Eh`, or, for a negative one, drawn with the next
/// picture once more.
fn arrive(api: &mut dyn Engine, walker: Far) {
    api.obj_invalidate(walker); // 0x0397E
    api.set_far_byte(walker.at(0x12), 0);
    let stands = api.far_byte(walker.at(0x15));
    let first = api.far_word(walker.at(0xC));
    api.set_far_word(walker.at(0xA), first.wrapping_add(u16::from(stands)));
    api.set_far_byte(walker.at(9), stands);
    api.set_far_word(walker.at(0x16), 0);
    let route = route(api);
    api.set_far_word(route.at(0x10), 0);
    let facing = api.far_word(walker.at(0x2E));
    if facing.cast_signed() < 0 {
        api.obj_invalidate(walker); // 0x039D1
    } else {
        face(api, walker, facing.wrapping_add(3));
    }
}

/// The walker's words `+4`, `+6` and `+0Eh`: its place and its scale.
fn place(api: &mut dyn Engine, walker: Far) -> [u16; 3] {
    [4, 6, 0xE].map(|at| api.far_word(walker.at(at)))
}

/// Stores a place and a scale in the walker's words `+4`, `+6`, `+0Eh`
/// and, the scale again, `+10h`.
fn put(api: &mut dyn Engine, walker: Far, [x, y, scale]: [u16; 3]) {
    api.set_far_word(walker.at(4), x);
    api.set_far_word(walker.at(6), y);
    api.set_far_word(walker.at(0xE), scale);
    api.set_far_word(walker.at(0x10), scale);
}

/// `0x039DC`–`0x03A8A`: moves a walker under way by `elapsed`
/// (`0248h:0035h`). Where that answers `FFFFh` and the walker's place or
/// scale is another than before, the walker is drawn with the next
/// picture where it is and where it was: the old three are put back for
/// the second call, the scale into word `+10h` as well, and the new ones
/// after it. An answer of 1 takes the walker to the end of its edge
/// (`0x03A8D`); any other does nothing.
fn move_on(api: &mut dyn Engine, walker: Far, elapsed: u16) {
    let before = place(api, walker);
    match api.walker_step(walker, elapsed) {
        0xFFFF => {
            let after = place(api, walker);
            if after == before {
                return; // 0x03A3B
            }
            api.obj_invalidate(walker); // 0x03A44
            put(api, walker, before);
            api.obj_invalidate(walker);
            put(api, walker, after);
        }
        1 => edge_end(api, walker),
        _ => {}
    }
}

/// `0x024E9`–`0x024F0` and its two copies: the place on a line of the
/// route for a walker `along` its edge. The line is two words, where it
/// begins and twice its length: the answer is the first plus the high word
/// of `along` times the second, signed, plus bit 15 of that product's low
/// word (`shl ax, 1 ; adc dx, …`).
fn on_line(api: &mut dyn Engine, line: Far, along: u16) -> u16 {
    let twice = i32::from(api.far_word(line.at(2)).cast_signed());
    let product = twice * i32::from(along.cast_signed());
    let [_, top, high, highest] = product.to_le_bytes();
    api.far_word(line)
        .wrapping_add(u16::from_le_bytes([high, highest]))
        .wrapping_add(u16::from(top >> 7))
}

/// `0248h:0035h(walker, elapsed)` (`0x024B5`–`0x0251D`): moves a walker
/// along the edge it is on by `elapsed`.
///
/// Answers zero, with nothing stored, for an `elapsed` of zero, a null
/// `walker` and a walker whose route, the far pointer `+24h`, is null.
/// Else the route's speed, word `+18h`, times `elapsed`, signed, is added
/// to how far along the edge the walker is, the route's word `+1Ah`. The
/// answer is 1, with nothing stored, where the product does not fit a
/// signed word (`0x024DA`) or the sum, in a word, has its top bit set
/// (`0x024DF`): the walker is at an end of the edge. Else the sum is
/// stored, and the walker's words `+4`, `+6` and `+0Eh` become the places
/// on the route's lines `+1Ch`, `+20h` and `+24h` for it (`0x024E9`), one
/// after the other; word `+10h` takes what `+0Eh` took. The answer is
/// `FFFFh` then.
pub(crate) fn step(api: &mut dyn Engine, walker: Far, elapsed: u16) -> u16 {
    if elapsed == 0 || walker == Far::NULL {
        return 0;
    }
    let route = pointer(api, walker.at(0x24));
    if route == Far::NULL {
        return 0;
    }
    let speed = api.far_word(route.at(0x18)).cast_signed();
    let Some(moved) = elapsed.cast_signed().checked_mul(speed) else {
        return 1; // 0x024E1
    };
    let along = moved
        .cast_unsigned()
        .wrapping_add(api.far_word(route.at(0x1A)));
    if along.cast_signed() < 0 {
        return 1;
    }
    api.set_far_word(route.at(0x1A), along);
    let x = on_line(api, route.at(0x1C), along);
    api.set_far_word(walker.at(4), x);
    let y = on_line(api, route.at(0x20), along);
    api.set_far_word(walker.at(6), y);
    let scale = on_line(api, route.at(0x24), along);
    api.set_far_word(walker.at(0xE), scale);
    api.set_far_word(walker.at(0x10), scale);
    0xFFFF
}

/// `0x03A8D`–`0x03B55`: a walker at the end of its edge.
///
/// It is drawn with the next picture. The node it has come to is the
/// first of the edge under way for a negative speed and the second else;
/// it becomes the route's word `+14h`, its id the walker's word `+28h`,
/// and its place and scale the walker's, which is drawn again. Then the
/// walker is sent on (`0x0348C`), and by the table of seven words at
/// `0316h:0A29h` an answer of zero sets the route's word `+10h` to 1, an
/// answer of 1 or above 6 does nothing, and one of 2 to 6 turns the
/// walker to that pose.
fn edge_end(api: &mut dyn Engine, walker: Far) {
    api.obj_invalidate(walker); // 0x03A93
    let route = route(api);
    let way = api.far_word(route.at(0x12));
    let end = if api.far_word(route.at(0x18)).cast_signed() < 0 {
        api.far_word(edge(api, way)) // 0x03AA6
    } else {
        api.far_word(edge(api, way).at(2))
    };
    api.set_far_word(route.at(0x14), end);
    let id = api.far_word(node(api, end).at(8));
    api.set_far_word(walker.at(0x28), id);
    let there = [0, 2, 4].map(|at| api.far_word(node(api, end).at(at)));
    put(api, walker, there);
    api.obj_invalidate(walker); // 0x03B1B
    match depart(api, walker) {
        0 => api.set_far_word(route.at(0x10), 1), // 0x03B3F
        pose @ 2..=6 => face(api, walker, pose),
        _ => {}
    }
}

/// `0316h:0A37h(walker, dir)` (`0x03B97`–`0x03BB3`): ends a pose of the
/// player's figure (`0316h:0D8Bh`) and turns the walker to the facing
/// `dir`, pose `dir` plus 3.
pub(crate) fn turn_face(api: &mut dyn Engine, walker: Far, dir: u16) {
    api.player_pose_end(); // 0x03B9C
    face(api, walker, dir.wrapping_add(3));
}

/// `0x03BC9`–`0x03C1A`: the facing the hotspot with the id `id` names,
/// the first such of the count: bits 12 and 13 of its word `+10h`, with
/// bit 1 turned over. Nothing for a null pointer at `[3405h]` and where no
/// hotspot's low twelve bits are `id`, which is so for every id above
/// `0FFFh`.
fn marked(api: &mut dyn Engine, id: u16) -> Option<u16> {
    let part = global(api, PART);
    if part == Far::NULL {
        return None;
    }
    let mut hotspot = pointer(api, part);
    for _ in 0..api.far_word(part.at(6)) {
        let word = api.far_word(hotspot.at(0x10));
        if word & 0xFFF == id {
            return Some(((word.cast_signed() >> 12).cast_unsigned() & 3) ^ 2); // 0x03C02
        }
        hotspot = hotspot.at(0x2E);
    }
    None
}

/// `0316h:0A54h(walker, id, facing)` (`0x03BB4`–`0x03D40`): stands the
/// walker at the node with the id `id`. Answers 1, and zero where no node
/// has the id.
///
/// A pose of the player's figure is ended first (`0316h:0D8Bh`). A
/// negative `facing` is replaced by the one the hotspot with that id
/// names (`0x03BC9`), and by 2 without one. The walker's route is taken
/// up and the walker taken out of its chain (`0x03196`) — before the node
/// is looked for, so that a walker sent to an id no node has is left in
/// no chain. Else the node's place, scale and layer become the walker's
/// and `id` its word `+28h`; the route's word `+14h` becomes the node,
/// `+12h` and `+16h` `FFFFh`, `+10h` and `+1Ah` zero; the walker is put
/// into the chain of its layer (`0x032C1`) and turned to the facing; its
/// kind of movement is cleared, its frame becomes byte `+15h` and its cel
/// the first cel plus that, and it is drawn with the next picture
/// (`02DBh:000Bh`).
pub(crate) fn snap(api: &mut dyn Engine, walker: Far, id: u16, facing: u16) -> u16 {
    api.player_pose_end(); // 0x03BC2
    let mut facing = facing;
    if facing.cast_signed() < 0 {
        facing = marked(api, id).unwrap_or(2); // 0x03C20
    }
    select(api, walker);
    graph(api);
    unchain(api, walker); // 0x03C5D
    let index = find(api, id);
    if index.cast_signed() < 0 {
        return 0; // 0x03C6E
    }
    let x = api.far_word(node(api, index));
    api.set_far_word(walker.at(4), x);
    let y = api.far_word(node(api, index).at(2));
    api.set_far_word(walker.at(6), y);
    let scale = api.far_word(node(api, index).at(4));
    api.set_far_word(walker.at(0x10), scale);
    api.set_far_word(walker.at(0xE), scale);
    let layer = api.far_byte(node(api, index).at(6));
    api.set_far_word(walker.at(0x2A), u16::from(layer));
    api.set_far_word(walker.at(0x28), id);
    let route = route(api);
    api.set_far_word(route.at(0x14), index);
    api.set_far_word(route.at(0x12), 0xFFFF);
    api.set_far_word(route.at(0x16), 0xFFFF);
    api.set_far_word(route.at(0x10), 0);
    api.set_far_word(route.at(0x1A), 0);
    chain(api, walker); // 0x03CFA
    face(api, walker, facing.wrapping_add(3));
    api.set_far_byte(walker.at(0x12), 0);
    let stands = api.far_byte(walker.at(0x15));
    api.set_far_byte(walker.at(9), stands);
    let first = api.far_word(walker.at(0xC));
    api.set_far_word(walker.at(0xA), first.wrapping_add(u16::from(stands)));
    api.obj_invalidate(walker); // 0x03D32
    1
}

/// `0x03D99`–`0x03DE6`: stores `value` in the word `+8` of every edge of
/// the ring of the node `index`, from the first, the node's word `+0Ah`,
/// until the ring is back at it; the next edge is an edge's word `+4`
/// where its first node is this one and its word `+6` else. A ring that
/// does not come back to its first edge is gone around without end.
fn ring(api: &mut dyn Engine, index: u16, value: u16) {
    let first = api.far_word(node(api, index).at(0xA));
    let mut way = first;
    loop {
        let edge = edge(api, way);
        api.set_far_word(edge.at(8), value);
        way = if api.far_word(edge) == index {
            api.far_word(edge.at(4)) // 0x03DCB
        } else {
            api.far_word(edge.at(6))
        };
        if way == first {
            return;
        }
    }
}

/// `0316h:0C87h(walker, id)` (`0x03DE7`–`0x03E37`): closes the edges of
/// the node with the id `id` on the walker's route: their word `+8`
/// becomes `0FFFh` (`0x03D99`). Where no node has the id, the route is
/// taken up and nothing else happens.
pub(crate) fn block(api: &mut dyn Engine, walker: Far, id: u16) {
    select(api, walker);
    graph(api);
    let index = find(api, id);
    if index.cast_signed() >= 0 {
        ring(api, index, 0xFFF); // 0x03E30
    }
}

/// `0316h:0CD8h(walker, id)` (`0x03E38`–`0x03E87`): opens the edges of the
/// node with the id `id` on the walker's route: their word `+8` becomes
/// zero (`0x03D99`). Where no node has the id, the route is taken up and
/// nothing else happens.
pub(crate) fn open(api: &mut dyn Engine, walker: Far, id: u16) {
    select(api, walker);
    graph(api);
    let index = find(api, id);
    if index.cast_signed() >= 0 {
        ring(api, index, 0); // 0x03E80
    }
}

/// `0316h:0D28h(walker)` (`0x03E88`–`0x03EB7`): stands the walker anew at
/// the node its word `+28h` names, facing as it does: a pose of the
/// player's figure is ended (`0316h:0D8Bh`), and `0316h:0A54h` gets the
/// walker, that word and the walker's word `+2Ch` divided, signed, by
/// the cels of a facing, both read after the pose's end. Answers what
/// that answers.
pub(crate) fn restore(api: &mut dyn Engine, walker: Far) -> u16 {
    api.player_pose_end(); // 0x03E8D
    let cels = u16::from(api.far_byte(walker.at(0x15))) + 1;
    let shown = api.far_word(walker.at(0x2C)).cast_signed();
    let facing = shown.wrapping_div(cels.cast_signed()).cast_unsigned(); // 0x03EA1
    let id = api.far_word(walker.at(0x28));
    api.walker_snap(walker, id, facing) // 0x03EB0
}

/// `0316h:0D58h()` (`0x03EB8`–`0x03EEA`): begins the pose of the player's
/// figure. Nothing happens where `[2266h]` is 2 or above, unsigned, or
/// the figure's kind of movement, byte `[225Ah]`, is not zero. Else the
/// figure is turned by pose 3, its kind of movement becomes 3, its byte
/// `[225Dh]` 4, its frame zero and its first cel and its cel `15h`.
pub(crate) fn pose_begin(api: &mut dyn Engine) {
    if api.word(PLAYER + 0x1E) >= 2 || api.byte(PLAYER + 0x12) != 0 {
        return;
    }
    let player = api.ds(PLAYER);
    face(api, player, 3); // 0x03ECC
    api.set_byte(PLAYER + 0x12, 3);
    api.set_byte(PLAYER + 0x15, 4);
    api.set_byte(PLAYER + 9, 0);
    api.set_word(PLAYER + 0xC, 0x15);
    api.set_word(PLAYER + 0xA, 0x15);
}

/// `0316h:0D8Bh()` (`0x03EEB`–`0x03F19`): ends the pose of the player's
/// figure. Nothing happens unless the figure's kind of movement, byte
/// `[225Ah]`, is 3. Else that is cleared, byte `[225Dh]` and the frame
/// become 6, the cel 6 and the first cel zero, and the figure is turned
/// by pose 5.
pub(crate) fn pose_end(api: &mut dyn Engine) {
    if api.byte(PLAYER + 0x12) != 3 {
        return;
    }
    api.set_byte(PLAYER + 0x12, 0);
    api.set_byte(PLAYER + 0x15, 6);
    api.set_byte(PLAYER + 9, 6);
    api.set_word(PLAYER + 0xA, 6);
    api.set_word(PLAYER + 0xC, 0);
    let player = api.ds(PLAYER);
    face(api, player, 5); // 0x03F13
}
