//! The sight in the middle of the screen, and how bright a cabinet is. Spec
//! 0003.
//!
//! Nothing here draws. Where the sight goes and how much brighter the lit
//! cabinet is are arithmetic, so both can be checked without a window.

use blitzkit::mesh::Transform;
use blitzkit::renderer::scene::{MeshId, Scene};
use blitzkit::text::Face;
use glam::{vec2, vec3, vec4, Vec2, Vec3, Vec4};

/// The sight itself. A cross, because it is one glyph in the font the engine
/// already loads and it has a middle.
pub const SIGHT: &str = "+";

/// How big the sight is drawn, the name under it, and the line under that.
pub const SIGHT_SIZE: f32 = 22.0;
pub const PROMPT_SIZE: f32 = 22.0;

/// The line under the name, and the help along the top, both of which are
/// set in the plain face.
///
/// **Bigger than they were, to stay the size they looked.** Arcade spec
/// 0110. `PressStart2P` fills its em: a cap is the whole of the size it is
/// asked for. A plain face spends part of its em on ascenders and
/// descenders, so the same number is a smaller letter, and the sentences
/// shrank the moment they changed face. 15 and 14 became 19 and 18.
pub const DETAIL_SIZE: f32 = 19.0;

/// How much of the window's width a line under the sight may use before it
/// wraps.
///
/// Centred text with no bounds is laid out from the middle in both directions
/// and runs off both edges, which is what Jake's line about the Sierpinski
/// tetrahedron did: ninety characters, centred, at twenty points.
pub const PROMPT_WIDTH: f32 = 0.55;

/// How far the foot of the prompt sits off the foot of the window, how far
/// apart its lines are, and the gap between the name and the line under it.
///
/// **At the bottom, because under the sight is on top of the thing.** Spec
/// 0109. It sat 34 under the middle, which is spec 0003's own wording, what
/// to press under the sight; and what you are pointing at is also under the
/// sight, so the plate covered the toy it was describing. Jake, playing: it
/// covers the actual thing it describes, it could be at the bottom of the
/// screen. The sight keeps the middle and the words go to the foot, which is
/// where nothing in this building is drawn.
pub const PROMPT_FOOT: f32 = 64.0;
pub const PROMPT_STEP: f32 = 30.0;
pub const PROMPT_GAP: f32 = 12.0;

/// What the name is written in, and what the line under it is written in.
///
/// **Two colours, because they are two things.** Jake: more distinct
/// colours. One is what you are pointing at and the other is what you can do
/// to it, and at one colour and two sizes the pair read as one paragraph
/// that happened to start big. Warm for the name, which is the marquee
/// colour this building already uses on a lit sight, and cool white for the
/// keys, which is the half you read every time rather than once.
pub const PROMPT_INK: Vec4 = vec4(1.0, 0.84, 0.42, 1.0);
pub const DETAIL_INK: Vec4 = vec4(0.90, 0.93, 1.0, 1.0);

/// The middle of the window, where the sight goes.
///
/// Text is laid out from its baseline down, so the glyph is lifted by half its
/// size to put the cross itself on the middle rather than under it.
pub fn sight_at(window: (f32, f32)) -> Vec2 {
    vec2(window.0 * 0.5, window.1 * 0.5 - SIGHT_SIZE * 0.5)
}

/// How wide a line under the sight may be before it wraps.
pub fn prompt_bounds(window: (f32, f32)) -> Vec2 {
    vec2(window.0 * PROMPT_WIDTH, crate::aim::UNBOUNDED)
}

/// One line of the prompt, placed, wrapped, coloured and set in a face.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub at: Vec2,
    pub say: String,
    pub size: f32,
    pub ink: Vec4,
    pub face: Face,
}

/// Which face a line is set in: the arcade one for a name, the plain one
/// for a sentence. Engine spec 0106, arcade spec 0110.
///
/// **A marquee and a sentence are two jobs.** `PressStart2P` is eight by
/// eight with no descenders, which is what a cabinet wants over it and the
/// wrong thing to read a line of instructions in. Jake, playing: even the
/// font could be better. The name of the thing you are pointing at stays in
/// it, because that is a marquee and this is an arcade.
pub const NAME_FACE: Face = Face::Arcade;
pub const SAYS_FACE: Face = Face::Plain;

/// The lines of the prompt, wrapped as they will be drawn and stacked at the
/// foot of the window.
///
/// **Wrapped here rather than left to the renderer.** The renderer wraps to
/// its bounds and `text::room_for` measures whatever string it is handed, so
/// a line left to wrap itself measures as one long row: the plate behind it
/// came out one row tall and wider than the window, and the second and third
/// rows of a long line were drawn over the room with nothing behind them.
/// Jake, in the browser build with the rig named under the sight: the text in
/// the middle vertical part of the screen runs off its background. The same
/// fault was found and fixed once already, for the lines in the room behind
/// the wall, and this is the other place that draws over what you are
/// looking at.
///
/// Stacked off each line's measured height rather than a step a line,
/// because a name that wraps would otherwise have the detail drawn through
/// it.
///
/// **Measured whole before any of it is placed.** Spec 0109. A block pinned
/// at its foot cannot be laid out a line at a time, since where the first
/// line goes depends on how many rows the last one wraps to, which is why
/// `prompt_at` is gone: a per line answer and a block with a bottom edge are
/// two accounts of where the words are, and this building has been bitten by
/// two accounts of one thing often enough to stop writing them.
pub fn said(window: (f32, f32), lines: Vec<(String, f32, Vec4, Face)>) -> Vec<Line> {
    let wide = prompt_bounds(window).x;
    let wrapped: Vec<(String, f32, Vec4, Face, f32)> = lines
        .into_iter()
        .map(|(say, size, ink, face)| {
            // measured and wrapped in the face it will be drawn in, or the
            // plate is the shape of a line nobody draws
            let say = blitzkit::text::wrapped_in(&say, size, wide, face);
            let tall = blitzkit::text::room_for_in(&say, size, face)
                .y
                .max(PROMPT_STEP);

            (say, size, ink, face, tall)
        })
        .collect();

    let tall: f32 = wrapped.iter().map(|one| one.4).sum::<f32>()
        + PROMPT_GAP * wrapped.len().saturating_sub(1) as f32;
    let mut down = window.1 - PROMPT_FOOT - tall;
    let mut out = Vec::with_capacity(wrapped.len());

    for (say, size, ink, face, step) in wrapped {
        out.push(Line {
            at: vec2(window.0 * 0.5, down),
            say,
            size,
            ink,
            face,
        });

        down += step + PROMPT_GAP;
    }

    out
}

/// What the engine calls a bound that does not bind.
pub const UNBOUNDED: f32 = blitzkit::renderer::render_text::UNBOUNDED_F32;

/// How far the shadow under the sight and the prompt is offset, and what
/// colour it is.
///
/// The prompt lands on whatever you are pointing at, and what you are pointing
/// at is the brightest thing in the room because the sight just lit it. White
/// on white is what that gives you: the name of the Sierpinski tetrahedron was
/// legible only where a dark face happened to sit behind a letter. Two pushes
/// rather than a pass the engine does not have.
///
/// The sight carries one too, and needs it more. On nothing it is dim on
/// purpose, and dim grey on a lit grey wall is nothing at all: from the
/// doorway it disappeared outright.
pub const SHADOW: f32 = 2.0;
pub const SHADOW_COLOUR: Vec4 = vec4(0.0, 0.0, 0.0, 0.85);

/// Where the shadow under a line of the prompt goes.
pub fn shadow_at(at: Vec2) -> Vec2 {
    at + Vec2::splat(SHADOW)
}

/// The sight's colour. Dim on nothing so it is not a thing in the way, and up
/// to full when it is on something, which is the room answering you.
pub fn sight_colour(on_something: bool) -> Vec4 {
    if on_something {
        vec4(1.0, 0.98, 0.9, 0.95)
    } else {
        vec4(0.72, 0.72, 0.78, 0.45)
    }
}

/// How a cabinet is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The box itself.
    pub body: Vec4,
    /// What the screenshot is multiplied by, so 1.0 is the picture as taken.
    pub screen: Vec4,
}

/// How much of itself an unlit screen keeps.
///
/// Spec 0003's number. 0.78 was what spec 0001 drew and it could not be seen
/// at all: against a picture at full strength that is a difference of under a
/// third, in a room lit at 0.55, across an aisle. This is a little over half.
pub const DIMMED: f32 = 0.42;

/// A cabinet's body, lit and not, and the dark one a game that will not run
/// gets.
const BODY: Vec4 = vec4(0.20, 0.19, 0.24, 1.0);
const BODY_LIT: Vec4 = vec4(0.46, 0.44, 0.52, 1.0);
const BODY_UNBUILT: Vec4 = vec4(0.13, 0.13, 0.14, 1.0);

/// The light in the room: a warm overhead sun and a cool fill under it.
///
/// This is what was making the room grey, and tinting the surfaces first was
/// treating the symptom. The sun was pure white and the fill was
/// `Vec3::splat(0.28)`, a perfectly neutral grey, and under a neutral light a
/// tinted surface comes back the colour it started as, at a lower brightness.
/// Nothing in the room could be any colour until the light was one.
///
/// Warm from above and cool in what it does not reach, which is how a room
/// with a light in it looks and is why a shadow reads as blue.
/// What the lit part of the moon comes to on screen, through
/// `sky::gives_off`. Cool, because the one thing everybody knows
/// about moonlight is that it is not warm.
///
/// **It was a multiplier of 28 and that threw the face away.** A colour
/// past one is a body giving light rather than taking it, and the fill
/// at midnight is 0.03, 0.04, 0.09, so 28 times it was a moon. It was
/// also 2.5 in blue: measured in the garden on 2026-11-12, the blue
/// channel sat at 255 across 1407 of the moon's 1483 pixels, so a third
/// of the range was gone before anything was drawn on the face. With
/// nothing on the face nobody could tell.
///
/// `gives_off` divides the fill back out, so what is written here is
/// what lands, and a face with craters on it has all three channels to
/// be drawn in. Spec 0065.
pub const MOON: Vec3 = glam::vec3(0.95, 0.96, 1.0);

/// Spec 0064's room, which is a dark room with lit bays in it.
///
/// **Dark on purpose, and it is the sphere that asks for it.** The first
/// build used this building's own floor, wall and ceiling, which are a pale
/// room, and the glass came back as a brown disc with a blown white bottom:
/// everything in it was within a shade of everything else, so the room was
/// in there and could not be read. A sphere squeezes the whole room into a
/// disc, so what it needs is a few bright things against a dark ground
/// rather than an evenly lit room. Spec 0064's spike said the same thing
/// about the hall's aisle and called it depth and variety with angle.
pub const GLASS_FLOOR: Vec4 = vec4(0.17, 0.18, 0.21, 1.0);
pub const GLASS_WALL: Vec4 = vec4(0.40, 0.35, 0.31, 1.0);
pub const GLASS_CEIL: Vec4 = vec4(0.15, 0.15, 0.17, 1.0);
pub const GLASS_PIER: Vec4 = vec4(0.62, 0.56, 0.48, 1.0);

/// The joinery on the stair up to spec 0064's room: the string, the rail,
/// the newels and the balusters.
///
/// **Timber against the room's stone, and the nook's timber at that.** The
/// flight climbs out of a room of oak shelves into a room of pale piers, so
/// the stair belongs to the one it starts in: a rail that matched the stone
/// would be a stair carved out of the floor above, which is not what a
/// building does. The rail and the newel caps are the lighter of the two
/// because they are the parts a hand goes on.
pub const GLASS_STRING: Vec4 = vec4(0.27, 0.16, 0.10, 1.0);
pub const GLASS_RAIL: Vec4 = vec4(0.46, 0.30, 0.17, 1.0);
pub const GLASS_BALUSTER: Vec4 = vec4(0.70, 0.64, 0.56, 1.0);

/// The lit panels over spec 0064's colonnade.
///
/// **Past one, because it has to be a light inside a marble as well as a
/// lamp on a wall.** The tracer knows the ambient and the sun and nothing
/// else, so a box the glass meets comes back as its colour times the
/// ambient. A panel under one would be a dark rectangle in the ball, which
/// is the opposite of what a lit room looks like through glass.
pub const GLASS_LAMP: Vec4 = vec4(3.4, 3.2, 2.8, 1.0);

/// The bowls on the stair up to it, which are a warmer and quieter light
/// than the bays: a flight wants enough to see the treads by and the room at
/// the top is the thing you are going to look at.
pub const GLASS_SCONCE: Vec4 = vec4(2.4, 2.1, 1.6, 1.0);

/// The worked stone in spec 0064's room: the bases and capitals on the
/// columns, the beams across the ceiling, and the mouldings on the plinth.
///
/// Lighter than the piers it sits on, because what a base and a capital do
/// is catch the light at the two ends of a shaft, and a moulding the same
/// colour as the thing it is on is a line drawn on it.
pub const GLASS_TRIM: Vec4 = vec4(0.72, 0.66, 0.57, 1.0);

/// A painting's own surface, and the gilt of the frame round it. Spec 0131.
///
/// **One, flat, in every channel.** Colour here is a multiplier, so any
/// tint at all is a reproduction somebody has put a filter over, and a
/// Bosch wants to be the colour Bosch painted it. What makes it sit in the
/// room rather than glow out of it is the lighting, which is the nook's
/// two lamps and nothing of the picture's own.
pub const CANVAS: Vec4 = vec4(1.0, 1.0, 1.0, 1.0);

/// The map in the corner: its border, its ground, the floor it draws and
/// the mark on it. Spec 0132.
///
/// **A ground you can see through and a floor you cannot.** The plate is
/// the help text's own, which this building already decided is how an
/// overlay sits over a room without becoming a grey box; the floor on it is
/// opaque, because a map you read the neon through is not a map.
pub const MAP_EDGE: Vec4 = vec4(0.62, 0.56, 0.44, 0.85);
pub const MAP_PLATE: Vec4 = vec4(0.03, 0.035, 0.05, 0.96);
pub const MAP_ROOM: Vec4 = vec4(0.74, 0.71, 0.63, 1.0);
pub const MAP_MARK: Vec4 = vec4(1.40, 1.05, 0.40, 1.0);
/// The trail's next station on the map, and the tick that says it is on
/// another storey.
///
/// **Brighter than anything else on the panel.** Everything else there is
/// the building, drawn in greys so that the one thing you are looking for
/// is the one thing that is not. It is not the mark's own colour either:
/// two yellow things on a small panel is a panel with nothing on it.
pub const MAP_STATION: Vec4 = vec4(0.30, 1.60, 1.45, 1.0);
pub const GILT: Vec4 = vec4(0.52, 0.40, 0.19, 1.0);

/// The sheet the building's plan is cut on, behind the rooms. Spec 0115.
///
/// **Cold, and darker than everything on it.** The rooms are `GLASS_TRIM`,
/// a pale stone, and the panelling behind is a warm brown lit to about the
/// same brightness, so the drawing had no edge anywhere. A grey ground
/// reads as another material against timber and gives the stone something
/// to be pale against.
pub const PLAN_SHEET: Vec4 = vec4(0.16, 0.16, 0.19, 1.0);

/// The room names on that plan. Spec 0115.
///
/// **A gold that gives off its own light.** They were `TRIM`, the
/// panelling's own brown, about three to one against the pale stone of a
/// room and mud in a cellar lit this low. Ink was the first answer and
/// Jake, with four of them side by side, said what he wanted instead:
/// *something stark, like a glowing gold.* Colour here is an unclamped
/// multiplier, so past one a thing is lit by nothing but itself, which is
/// what makes this readable on a wall whose lamps are at either end of it.
///
/// Brighter than `BRASS * 2.2`, which is what the mark that says where you
/// are standing is drawn at, so a name crossing that mark is still read.
/// What that costs is that the mark is no longer the only thing on the
/// panel giving off light, and the mark is the one thing a reader is
/// hunting for. If it stops standing out, it is the mark that moves, not
/// these: a cool one against the gold is the obvious answer and
/// `MAP_STATION` already exists.
pub const PLAN_INK: Vec4 = vec4(2.40, 1.95, 0.85, 1.0);

/// And the floor it all stands on, which was one flat slab.
///
/// A border and a panel, laid on the floor rather than in it: two faces in
/// one plane fight, and this building has spent four sittings on that. The
/// panel is the darker of the two so the ball has something quiet under it.
pub const GLASS_BORDER: Vec4 = vec4(0.34, 0.33, 0.36, 1.0);
pub const GLASS_PANEL: Vec4 = vec4(0.13, 0.14, 0.17, 1.0);

/// The plasma globe standing beside that ball. Spec 0122.
///
/// **The shell leans on spec 0018 of the engine and the plasma on colour
/// being unclamped.** Alpha under one on the glass, so the engine draws it
/// after everything solid and what is inside shows through; every channel
/// of a filament past one, so it gives off rather than takes, which is what
/// the neon over the hall and the coals in the hearth both do.
///
/// **One channel stays under one, which is what keeps it violet.** The
/// first go was past one in all three and came out white: the screen clips
/// at one, so a colour over it everywhere is the same colour as every other
/// colour over it everywhere, and the reflection in the ball beside it was
/// the only place the violet survived, because there it is dimmer. Neon
/// does the same thing one room away, at 0.70 against 3.04 and 3.2.
///
/// The electrode is dimmer than what comes off it. It is the one solid thing
/// in there and a core as bright as its own filaments is a white marble with
/// threads on it.
/// **And a filament is two colours, not one.** Jake, with a photograph of
/// the real thing: it is white where it leaves the electrode and violet by
/// the time it reaches the glass, because what is hottest is whitest. One
/// colour dimmed along its run is a violet thread turned down, which is a
/// different thing and reads as paint.
pub const PLASMA_GLASS: Vec4 = vec4(0.58, 0.56, 0.72, 0.16);
pub const PLASMA_HOT: Vec4 = vec4(3.6, 2.9, 4.4, 1.0);
pub const PLASMA: Vec4 = vec4(3.4, 0.60, 4.2, 1.0);
pub const PLASMA_CORE: Vec4 = vec4(1.12, 0.62, 1.28, 1.0);

/// And the stem that carries the electrode, which is the piece that says the
/// thing is a lamp and not a marble. Dark, because everything above it is
/// not.
pub const PLASMA_STEM: Vec4 = vec4(0.17, 0.16, 0.18, 1.0);

pub const SUN: Vec3 = glam::vec3(1.0, 0.88, 0.72);

/// And the sun's own disc, which is a different thing from the light it
/// casts: `SUN` is what falls on the building, and this is what the thing
/// in the sky comes to on screen.
///
/// **Past one by a long way, because a sun is the brightest thing there
/// is.** Like `MOON` it is what lands rather than what multiplies, so it
/// goes through `sky::gives_off`. Where the moon asks for 0.95 this
/// asks for eleven: it clips to white through the middle and keeps a warm
/// edge where the picture falls off, which is what looking at one does.
/// Warmer than `SUN` by a little, because the disc is the hot body and
/// not the light after the air has had it.
pub const SUN_DISC: Vec3 = glam::vec3(11.0, 9.4, 7.4);
pub const SUN_STRENGTH: f32 = 0.62;
pub const FILL: Vec3 = glam::vec3(0.15, 0.18, 0.29);

/// The room's own surfaces.
///
/// The floor, the walls and the plinths were all one colour at four
/// brightnesses, every one of them between 0.12 and 0.24 of the same hue, and
/// a plinth was the wall behind it exactly, so the row of shapes had nothing
/// to stand against.
///
/// FLOOR is a tint on the carpet rather than a colour of its own, near white so
/// the weave comes through as it was made. The walls are properly warm rather
/// than nudged, so the cabinets read as cool objects in a warm room. The
/// plinths are lighter than both, because what stands on them is pale.
pub const FLOOR: Vec4 = vec4(0.95, 0.95, 1.0, 1.0);
pub const WALL: Vec4 = vec4(0.30, 0.22, 0.16, 1.0);

/// The worn track in the carpet, per spec 0020.
///
/// Dark, which is the thing that is easy to get backwards here. Wear is
/// flattened pile and flattened pile is paler than standing pile, so the
/// first reading of this was a pale grey wash. A pale grey wash on this floor
/// is a searchlight: the weave's ground is 16 of 255, which is five
/// thousandths of full once it is in linear light, and the hardware blends in
/// linear light, so a sixth of an alpha of a 0.6 grey comes out twenty times
/// the floor it is lying on.
///
/// And then dark enough to see, which is the other half and was got wrong the
/// other way. The first dark grey here doubled the ground in linear light and
/// was invisible: two frames of the same bay with it on and off, differenced,
/// came back four code values of 255 apart at the middle of the lane. Twice
/// nothing is nothing. What this is measured in now is what the screen
/// actually shows, and that is why the test on it converts back out of linear
/// light before it counts anything.
///
/// At 0.085 the same difference is eighteen, which is a floor plainly a
/// different tone where the feet have been and is still nowhere near a lamp.
/// The alpha is what quietens the weave on top of that: a third of it takes
/// the bright threads down a quarter, so the confetti goes dim in the lane
/// rather than being painted over. Worn carpet is a weave gone quiet rather
/// than a weave gone pale, and that is what this does.
///
/// Its colour is multiplied by whatever light falls on it like any other
/// surface, so what it does to the carpet holds at any brightness and the
/// hint reads the same in a lit bay as in a dark one.
pub const WORN: Vec4 = vec4(0.085, 0.085, 0.085, 0.30);
/// The cradle on its bench: its frame, its ropes and its balls. Spec 0006.
pub const CRADLE_FRAME: Vec4 = vec4(0.20, 0.21, 0.25, 1.0);
pub const CRADLE_ROPE: Vec4 = vec4(0.62, 0.60, 0.56, 1.0);
pub const CRADLE_BALL: Vec4 = vec4(0.80, 0.82, 0.88, 1.0);

/// The metronome: its case, the plate the needle swings against, the needle,
/// the bob under the pivot and the weight that slides up it. Spec 0006.
///
/// Wood and brass, which is what one of these is made of, and the one thing in
/// the nook that is not grey or steel.
pub const CASE: Vec4 = vec4(0.32, 0.19, 0.11, 1.0);
pub const CASE_PLATE: Vec4 = vec4(0.50, 0.44, 0.36, 1.0);
pub const NEEDLE: Vec4 = vec4(0.72, 0.70, 0.64, 1.0);
pub const PENDULUM: Vec4 = vec4(0.22, 0.23, 0.27, 1.0);
pub const SLIDING_WEIGHT: Vec4 = vec4(0.88, 0.72, 0.32, 1.0);

/// The notches up the plate, and the one the weight is in.
///
/// The one it is in glows, which is the only way to see where the weight is set
/// from more than a step away. Colour past 1 glows with no light on it, as the
/// cabinets' bands do.
pub const NOTCH: Vec4 = vec4(0.34, 0.30, 0.25, 1.0);
pub const NOTCH_ON: Vec4 = vec4(1.8, 1.5, 0.7, 1.0);

/// The gyroscope: its stand, its axle, the wheel, and the stud on the rim that
/// says it is turning. Spec 0006.
///
/// A wheel is a round thing and a round thing spinning looks still, so without
/// the stud the only way to tell a spun one from a stopped one is that it has
/// not fallen over. Which is the point, but it should not be the only evidence.
pub const STAND: Vec4 = vec4(0.30, 0.29, 0.33, 1.0);
pub const SPINDLE: Vec4 = vec4(0.62, 0.60, 0.56, 1.0);
pub const FLYWHEEL: Vec4 = vec4(0.72, 0.60, 0.30, 1.0);
pub const STUD: Vec4 = vec4(1.7, 0.9, 0.5, 1.0);
pub const GIMBAL: Vec4 = vec4(0.78, 0.79, 0.84, 1.0);

/// The study the nook is furnished as: the bookcases, the candles and their
/// flames. Spec 0006.
///
/// Dark wood against the arcade's cool grey, because the whole point of the nook
/// is that it is not the arcade. A flame is past 1 in every channel, so it glows
/// with no light on it, the way a cabinet's band does.
pub const BOOKCASE: Vec4 = vec4(0.26, 0.15, 0.09, 1.0);
pub const SHELF: Vec4 = vec4(0.32, 0.19, 0.11, 1.0);

/// The lettering on a book's spine, per spec 0006.
///
/// Gilt, and dimmer than it looks written down: these are small enough that
/// bright lettering reads as a row of white dashes rather than as words.
pub const SPINE_LETTERS: Vec4 = vec4(0.86, 0.74, 0.44, 1.0);
/// The panelling: the panels themselves, and the skirting, rail and cornice
/// that frame them.
///
/// Dark wood against the arcade's grain. Panelled below the rail and plain
/// above it, which is what a panelled room is, and the trim a shade lighter
/// than the panels so the mouldings read as mouldings rather than as a flat
/// wall of one brown.
pub const PANEL: Vec4 = vec4(0.23, 0.13, 0.08, 1.0);
pub const TRIM: Vec4 = vec4(0.34, 0.21, 0.12, 1.0);

/// The sconces on the wall: the bracket, and the shade that glows.
///
/// A shade past 1 in every channel burns with no light on it, the way a
/// cabinet's band does, so the fitting looks lit rather than painted.
pub const SCONCE: Vec4 = vec4(0.46, 0.34, 0.14, 1.0);

/// The body of spec 0050's cube, which every sticker is bright against.
///
/// Near black rather than black. A true black cubie against a near black
/// gap between cubies is one shape with no lines in it, and the lines are
/// what say it is twenty-six things.
pub const CUBIE: Vec4 = vec4(0.055, 0.055, 0.065, 1.0);

/// An eye. Spec 0033's face, which only the guests have.
///
/// Dark and not black: black at this size is a hole punched in a head, and
/// what reads as an eye is something slightly warmer than the shadow the
/// brow would throw.
pub const EYE: Vec4 = vec4(0.10, 0.09, 0.11, 1.0);
/// How bright a fitting's own glass burns, for the lamp it holds.
/// Spec 0097.
///
/// **Was one colour for every fitting in the building.** `SHADE` was
/// (2.6, 1.9, 1.1) and the gallery's pendants, the nook's, the baths'
/// sconces, the cellar's table lamp, the sign's and the mirrors' all glowed
/// it alike, whether the lamp inside was 1.45 or 0.35. Jake: the lamps and
/// sconces themselves should all glow commensurate with the highlighting
/// and shadowing they give off.
///
/// The garden's lantern already did this and is where the shape comes from:
/// `LANTERN_LIT * (0.35 + lit * 2.2)`, with its own comment saying the
/// window burns by the same number the lamp inside it uses rather than a
/// second one. This is that line for every other fitting.
///
/// **A floor and not a plain multiple.** The weakest lamp here is the
/// mirrors' at 0.35, and a fitting scaled straight by that lands under one
/// in every channel, which in this engine is a thing with no light of its
/// own: a grey box screwed to the wall. The floor is what keeps the dimmest
/// one glass and the scale is what keeps it dimmer than the gallery's.
pub fn fitting(colour: Vec3, lit: f32) -> Vec4 {
    (colour * (GLOWS_FROM + lit * GLOWS_BY)).extend(1.0)
}

/// How much of its own colour a fitting gives off, with nothing shining on
/// it. Spec 0097.
///
/// One, which is the colour `fitting` worked out and nothing more: that
/// colour is already past one in its brightest channel for every lamp in
/// the building, and a channel past one on an eight bit canvas is the whole
/// of what a glow is. The ambient and whatever else lands on the shade go
/// on top, so a fitting in a bright room is brighter still.
pub const GLOWS: f32 = 1.0;

pub const GLOWS_FROM: f32 = 1.15;
pub const GLOWS_BY: f32 = 1.05;

/// A lit ceiling panel in the hall's grid, which is the same idea at the cold
/// end: past white, so it reads as a thing giving light rather than a pale
/// tile with a lamp pointed at it.
///
/// **Pushed as a fitting and not as a surface**, per `push_fitting` and the
/// engine's spec 0105. Past white alone is not enough: a surface still takes
/// what the room gives it and what the angle leaves, so the panel almost
/// overhead clipped to white while the one you saw nearly edge on read blue,
/// and one that happened to sit over a gallery lamp read whiter than either.
/// Twenty identical diffusers that do not match is the one thing a ceiling
/// of them cannot be. Jake found it on 2026-11-21 and did not let go of it
/// through two wrong theories of mine.
pub const CEIL_PANEL: Vec4 = vec4(1.7, 1.9, 2.3, 1.0);

/// What the room says about something nobody has compiled.
///
/// One sentence and not two. A cabinet in the hall and cascada's bench in the
/// nook are the same condition, which is a fresh checkout where only the arcade
/// has been built, and they had a line each. Two lists of the same thing is how
/// a sconce ended up hanging in a doorway.
///
/// It said "Not built. Run ./check-all", which is a shell command standing in
/// a room. True, and useful to exactly one person, who already knows. An
/// arcade has its own word for a machine that will not start and it is taped
/// to the glass: anyone can read it, and the one person who needs to know why
/// is the one person who can work it out.
pub const NOT_BUILT: &str = "Out of order";

/// What the cellar is furnished with: the racks, the bottles in them, the
/// barrels, and the hoops round the barrels. Spec 0007.
///
/// Dark. The one bright thing down there is the table and everything else is
/// what you can make out round it, which is what a room downstairs is for.
/// Glass is nearly black and takes its shape from the light that catches it.
pub const RACK: Vec4 = vec4(0.26, 0.17, 0.11, 1.0);
/// What a bottle of wine is made of, which is nearly black glass.
///
/// Four of them and not one. Bottles come in dead leaf green for reds, a
/// browner glass for some of them, and a pale one for whites, and a rack of
/// four hundred identical bright green ones is a crate of lager. These are all
/// darker than they look written down: glass holding red wine passes almost no
/// light, and what you see of a bottle in a cellar is the highlight on it
/// rather than the colour of it.
pub const BOTTLES: [Vec4; 4] = [
    vec4(0.035, 0.070, 0.040, 1.0),
    vec4(0.055, 0.045, 0.028, 1.0),
    vec4(0.030, 0.052, 0.055, 1.0),
    vec4(0.105, 0.115, 0.075, 1.0),
];

/// And the cork in the end of it, which is the one pale thing on a bottle and
/// most of what says the bottle is full.
pub const CORK: Vec4 = vec4(0.52, 0.40, 0.25, 1.0);

pub const BARREL: Vec4 = vec4(0.33, 0.21, 0.13, 1.0);
pub const HOOP: Vec4 = vec4(0.20, 0.19, 0.18, 1.0);
pub const LID: Vec4 = vec4(0.25, 0.16, 0.10, 1.0);

/// The one book that opens the wall. Spec 0007.
///
/// Over one in every channel, so it carries a little light of its own with
/// nothing lighting it, the way a cabinet's band does. Nothing like as much:
/// a band is at 3.2 and that is neon. This is a book that catches a light which
/// is not there, which is the most a secret door can give away and still be one.
///
/// Its own colour rather than its spine brightened. The spines come off a seed
/// and some of them are nearly black, so a multiplier would have made the
/// handle a slightly less dark book on a shelf of dark books, which is no tell
/// at all.
pub const BOOK_HANDLE: Vec4 = vec4(1.55, 1.30, 0.80, 1.0);

/// The pool table in the cellar: the cloth, and how thick a rail is. Spec 0007.
///
/// Green, because a pool table is green, and it is the one saturated thing in a
/// room of stone. The hall is neon and the nook is wood and books, so a cellar
/// with one green rectangle in it is a room with a pool table in it and not a
/// room with furniture.
/// And the mouth of a pocket, which is darker than anything else in the room,
/// because what you are looking at is a hole.
pub const POCKET: Vec4 = vec4(0.04, 0.035, 0.03, 1.0);
pub const CLOTH: Vec4 = vec4(0.10, 0.42, 0.22, 1.0);

/// The sights down the rails, in bone, and the net under a pocket, which is
/// leather and string and reads as neither if it is lit like timber.
pub const DIAMOND: Vec4 = vec4(0.88, 0.85, 0.76, 1.0);
pub const NET: Vec4 = vec4(0.30, 0.23, 0.17, 1.0);

/// What stands on the mantel. Spec 0007.
///
/// Brass, wax, a clock in a dark case with a pale face, and cut glass. A mantel
/// with nothing on it is a shelf, and the one thing a room with a fire in it
/// always has is a few things lined up over the fire.
pub const BRASS: Vec4 = vec4(0.60, 0.44, 0.17, 1.0);

/// Stainless, for a handrail. Spec 0206.
///
/// **Not [`BRASS`], which is what this room's other metal is.** The rail
/// in Jake's photograph is a dull steel tube, and brass beside a tiled
/// band reads as a fitting from a different building.
pub const STEEL: Vec4 = vec4(0.62, 0.65, 0.68, 1.0);
pub const WAX: Vec4 = vec4(0.86, 0.80, 0.66, 1.0);
pub const WICK: Vec4 = vec4(2.8, 1.5, 0.5, 1.0);
pub const CLOCK_CASE: Vec4 = vec4(0.22, 0.10, 0.07, 1.0);
/// A shade over one in every channel, so the dial carries its own light the way
/// the book that opens the wall does. It faces into the room and the fire is in
/// the wall behind it, so lit only by what reaches it a clock face sits in its
/// own shadow, which is the one part of a clock that has to be readable.
pub const CLOCK_FACE: Vec4 = vec4(1.22, 1.14, 0.94, 1.0);
pub const CRYSTAL: Vec4 = vec4(0.54, 0.46, 0.40, 1.0);
pub const PORT: Vec4 = vec4(0.30, 0.05, 0.07, 1.0);

/// The clock in the back room, per spec 0130.
///
/// The wheels are brass and the arbors and hands are blued steel, which is
/// what a movement is made of and what makes a wheel read as a wheel
/// against the wall behind it.
///
/// **And the ring is the cubes' own white, burning.** Jake: it would be
/// fitting if the white glowed with the brightness of the cubes in the
/// load, same room after all. It was a warm bone, which is a second white
/// in a room that already had one, so the hue is `BACK_CUBE` now and there
/// is one white in here.
///
/// **The push over one is the part that is not simply the cubes' number.**
/// Nothing in that bay glows: the block is 0.88 and what makes it read as
/// bright is a bulb over it and a near-black lining behind it. A ring on a
/// grey wall with neither of those, given 0.88, is a grey ring. So it
/// carries the colour and burns the way the gauge bars beside it do, which
/// is what the cubes look like rather than what they are.
pub const WHEEL: Vec4 = vec4(0.66, 0.50, 0.21, 1.0);
pub const ARBOR: Vec4 = vec4(0.26, 0.28, 0.33, 1.0);
pub const DIAL_GLOW: f32 = 1.45;

pub fn dial_ring() -> Vec4 {
    BACK_CUBE * DIAL_GLOW
}
pub const HAND: Vec4 = vec4(0.14, 0.15, 0.19, 1.0);

/// And the seconds hand, which is the one hand on a clock that visibly
/// moves.
///
/// **Red, because the question it answers is whether the thing is
/// running.** The hour and the minute hands turn at half a degree and six
/// degrees a minute, so a clock read for ten seconds says nothing about
/// itself with those two: what says it is this one going round once a
/// minute, and it has to be the thing you see first.
pub const SECOND_HAND: Vec4 = vec4(0.62, 0.12, 0.09, 1.0);
pub const BOB: Vec4 = vec4(0.72, 0.56, 0.24, 1.0);

/// And the digital readout beside it: a segment alight, and one that is
/// not.
///
/// **Over one, so a segment burns rather than taking the room's light**,
/// which is the same argument the gauge bars on the bench are made with
/// and the same reason: a readout that goes dim when somebody stands in
/// front of the bulb is a readout you read by moving your head, and this
/// wall is the far end of the room from that bulb. It is drawn as a
/// fitting, which is how this building says a thing has light of its own:
/// over one on `push_material` still takes the room's light, and an amber
/// meant to burn came back the colour of weak tea.
///
/// **Low in green and lower in blue**, because a glow washes toward white
/// and the first one that burned came out lemon.
///
/// The dark one is barely over the board it is on. A display is a figure
/// because the segments it is not using are still there.
pub const READOUT_LIT: Vec4 = vec4(2.30, 0.60, 0.10, 1.0);
pub const READOUT_DARK: Vec4 = vec4(0.09, 0.055, 0.035, 1.0);

/// The way down and the room at the bottom of it. Spec 0007.
///
/// Stone, because a cellar is the one room in the building that is not finished.
/// The nook is panelled and carpeted and lit by its own sconces and the hall is
/// neon; this is under both of them and looks it. The treads are the nook's own
/// boards carried down the stair, because that is where the stair starts.
/// Warm. It was a neutral grey, which is what a basement is: the point of this
/// room is that it is the warmest in the building, warmer than the nook, and a
/// grey room with a fire in it is a grey room.
pub const CELLAR: Vec4 = vec4(0.40, 0.25, 0.20, 1.0);
pub const CELLAR_FLOOR: Vec4 = vec4(0.42, 0.21, 0.14, 1.0);

/// The panelling down there, in four timbers.
///
/// Oak, elm, a darker oak and something closer to walnut. One brown repeated
/// down a wall is hardboard; what makes a panelled room read as wood is that no
/// two boards beside each other are quite the same.
pub const TIMBER: [Vec4; 4] = [
    // mahogany, and three things that sit beside it: rosewood, a redder
    // mahogany, and walnut for the darkest bays
    vec4(0.46, 0.17, 0.11, 1.0),
    vec4(0.38, 0.14, 0.11, 1.0),
    vec4(0.52, 0.21, 0.13, 1.0),
    vec4(0.31, 0.15, 0.10, 1.0),
];

/// The stiles, rails, skirting and cornice, which are darker than the panels
/// they hold. A frame the same colour as its panel is not a frame.
pub const TIMBER_TRIM: Vec4 = vec4(0.26, 0.11, 0.08, 1.0);

/// The ceiling: its beams, the panel sunk in each coffer, and the carved boss
/// where four beams meet.
///
/// Darker than the walls, because a ceiling is further from every light in a
/// room and a ceiling the same value as the walls reads as no ceiling at all.
pub const RAFTER: Vec4 = vec4(0.30, 0.13, 0.09, 1.0);
pub const COFFER: Vec4 = vec4(0.38, 0.17, 0.12, 1.0);
pub const BOSS: Vec4 = vec4(0.52, 0.38, 0.17, 1.0);

/// The fireplace: its stone, the dark of the opening, the logs, and what
/// is still glowing.
///
/// The ember is far over one, because a fire is the thing in a room that
/// is brighter than the room. Colour here is an unclamped multiplier, so
/// these are the one surface in the building that is a light as well as a
/// thing. The flame's own colour is no longer among them: since spec 0359
/// the engine works that out of the temperature.
pub const HEARTH: Vec4 = vec4(0.58, 0.40, 0.31, 1.0);
pub const FIREBOX: Vec4 = vec4(0.05, 0.03, 0.02, 1.0);
pub const LOG: Vec4 = vec4(0.17, 0.10, 0.06, 1.0);
pub const EMBER: Vec4 = vec4(3.4, 0.9, 0.2, 1.0);

/// A coal that is not currently alight, which is most of them.
pub const COAL: Vec4 = vec4(0.16, 0.08, 0.06, 1.0);

/// The dominoes on cascada's bench. Spec 0006.
///
/// Pale, because they are the one thing on a bench in that room meant to be
/// read as a picture rather than worked, and the benches under them are dark.
pub const DOMINO: Vec4 = vec4(0.84, 0.82, 0.76, 1.0);

/// The sign hung over the aisle. Spec 0006.
///
/// Painted wood and gilt rather than neon and a tube. The hall is a dim neon
/// box and the nook is the one room in the building that is not, so the thing
/// that sends you to it is made of what is down there and not of what is out
/// here. The gilt is the rug's thread and the globe's brass, which are the two
/// other warm things in the building.
/// The room's own neon sign, per `neon`.
///
/// The can is nearly black. It is the one surface in the room that wants to be
/// a hole with light in front of it, since a lit tube against a lit box is a
/// box.
///
/// Two colours and not one. A single tube reads as a lit bar, which is what the
/// cabinets were called before they had names on them, and every neon sign ever
/// bent has the outline in one colour and the word in another.
pub const ARCADE_CAN: Vec4 = vec4(0.05, 0.045, 0.06, 1.0);
pub const ARCADE_STEM: Vec4 = vec4(0.26, 0.26, 0.29, 1.0);

/// The tube and the lettering, both burnt at the multiplier the cabinets' bands
/// use, so one number says how hot the neon in this room runs.
pub fn arcade_tube() -> Vec4 {
    (glam::vec3(0.22, 0.95, 1.0) * NEON).extend(1.0)
}

pub fn arcade_letters() -> Vec4 {
    (glam::vec3(1.0, 0.26, 0.62) * NEON).extend(1.0)
}

/// The spa, per spec 0008. Tile and plaster rather than the cellar's mahogany:
/// panelling belongs in a library and would not last a week over a pool, which
/// is the kind of reason a room should be able to give for what it is made of.
pub const SPA_TILE: Vec4 = vec4(0.62, 0.59, 0.55, 1.0);
pub const SPA_WALL: Vec4 = vec4(0.74, 0.71, 0.67, 1.0);

/// The inside of the basin, which is what gives the water its colour: a
/// heightfield is see-through and most of what you look at through it is this.
pub const SPA_BASIN: Vec4 = vec4(0.30, 0.52, 0.56, 1.0);
pub const SPA_STEP: Vec4 = vec4(0.38, 0.58, 0.60, 1.0);

/// Cedar for the tub, pine for the sauna, iron for the stove.
pub const SPA_TUB: Vec4 = vec4(0.43, 0.25, 0.16, 1.0);
pub const SAUNA_TIMBER: Vec4 = vec4(0.64, 0.46, 0.27, 1.0);
pub const SAUNA_BENCH: Vec4 = vec4(0.72, 0.54, 0.33, 1.0);
pub const SAUNA_STOVE: Vec4 = vec4(0.15, 0.14, 0.14, 1.0);

/// The water itself, and what it is lit by.
///
/// Alpha under one, so spec 0018 of the engine draws it see-through and the
/// basin under it shows. A pool you cannot see into is a blue lid.
///
/// **This one is the fountain's pour and nothing else now.** It was the
/// pool's as well until 2026-11-28, which was two questions sharing one
/// number because the answers happened to agree: a sheet falling off a
/// shelf in a lit room, and a body of water lit from inside its own walls.
/// Jake asked for the second to read like a photograph of a night pool and
/// the first should not have followed it there. See `POOL_WATER`.
pub const WATER: Vec4 = vec4(0.20, 0.50, 0.60, 0.30);

/// The pool's own water, which is a different question from the pour.
///
/// **Blue rather than the green it was.** The reference Jake gave on
/// 2026-11-28 is a pool at night lit by lamps in its own walls, and the
/// whole of its colour is that: a saturated blue that the lamps drive and
/// everything else in the room fails to reach. At `WATER`'s 0.20 red and
/// 0.50 green the same lamps came back a pale sea green.
///
/// **And clearer, not murkier.** The strongest thing in the photograph is
/// the tiled floor read through the water, bright under each lamp and
/// falling off between them. Alpha going up hides that; what makes the
/// water read as a body is the tint and the light in it rather than how
/// much of the floor it swallows.
pub const POOL_WATER: Vec4 = vec4(0.05, 0.34, 0.86, 0.26);
/// Spec 0133's place: the shore you land on and the water you cross. The
/// room standing over it wears `glass`'s own colours, because it is that
/// room drawn a second time rather than a model of it.
///
/// **Pale and warm against everything else here.** This building is night,
/// firelight and neon; that one is a morning. The first frame has to say so
/// before anything else does, which is why the ground is nearly white rather
/// than a green somebody has to look at twice.
pub const SHORE: Vec4 = vec4(0.82, 0.78, 0.68, 1.0);
/// The water between the two shores.
///
/// **Deeper than it was, because the sand under it is nearly white.** At
/// 0.42 alpha over `SHORE` the two summed to a pale wash and the whole
/// crossing read as mist rather than water: it was a flat quad then, and
/// a flat quad hides that. With a real surface on it the shading is
/// visible and so is the washing out. Still see-through, since the whole
/// argument for this water is that it is shallow and you walk in it, but
/// carrying enough of its own colour to be a colour.
pub const SHALLOWS: Vec4 = vec4(0.26, 0.58, 0.62, 0.64);
/// The ground the wheat grows out of, which is most of the ground here.
/// Spec 0334.
///
/// **Because the crop stops and the ground does not.** `elysium::wheat`
/// is grown round the eye out to `WHEAT_REACH`, and standing on the near
/// shore you look clean across the water at a far shore that is further
/// off than that: the stalks end at a line and sand runs from there to
/// the colonnade. The field solves this by never letting you see the
/// line, which it can because grass goes on in every direction. Here
/// there is forty metres of open water in the way and the line is at the
/// other side of it.
///
/// So the ground is the crop's own colour and the stalks stand out of
/// something that already is what they are. Past the reach it reads as
/// the field going on, which is what it is.
///
/// Darker and browner than `SHORE` and than the wheat over it: soil
/// between stalks is in their shade all day.
pub const ELYSIUM_FIELD: Vec4 = vec4(0.60, 0.50, 0.30, 1.0);

/// The house at the end of Elysium's lane, its roof, and the trees that
/// line the way up to it. Spec 0334.
///
/// **Warm, and lighter than the ruin it stands behind.** The colonnade
/// is weathered stone and this is a house somebody keeps: the one thing
/// out here that is not falling down. Its front faces away from the sun
/// at this hour and is lit by the sky, so the reflectance carries the
/// warmth the light will not.
pub const ELYSIUM_HOUSE: Vec4 = vec4(1.62, 1.16, 0.70, 1.0);

/// Its roof, which is the half of it you see from across the water.
///
/// Red, because a tile is, and dark enough to read against a gold field
/// from two hundred metres. The one saturated thing in the place.
pub const ELYSIUM_TILES: Vec4 = vec4(1.80, 0.80, 0.46, 1.0);

/// The reveal's returns and soffit, the band round the opening, and the
/// leaf standing open against the return.
///
/// **Three values apart, because a door is read by contrast.** Jake, in
/// front of the first one: *it doesn't quite read like a door, just a
/// flat panel in a wall.* It was a lit rectangle on a wall that was
/// itself nearly as bright, so nothing in it was darker than anything
/// else and there was no hole.
///
/// The reveal is under the wall, since it faces into the house and only
/// the lamp reaches it. The surround is over it and cooler, which is
/// the stone a door is framed in. The leaf is far under both, because
/// what makes it read from up the lane is that it is dark against the
/// light behind it.
pub const ELYSIUM_REVEAL: Vec4 = vec4(0.92, 0.70, 0.46, 1.0);
pub const ELYSIUM_SURROUND: Vec4 = vec4(1.25, 1.06, 0.84, 1.0);
pub const ELYSIUM_LEAF: Vec4 = vec4(0.30, 0.20, 0.13, 1.0);

/// The light standing in the open door at the end of the lane.
///
/// **Past one, so it glows with nothing shining on it.** What had to
/// carry two hundred metres is the opening and not what is near it, and
/// a lamp lights what is near it. The cellar's neon works this way for
/// the same reason.
///
/// Warm and not white: it is the one light in Elysium that is not the
/// sun, and at this hour the sun is orange on the horizon.
pub const ELYSIUM_DOORLIGHT: Vec4 = vec4(3.60, 2.50, 1.30, 1.0);

/// And the cypresses.
///
/// **Nearly black, which is what they are for.** Everything else in
/// Elysium lies down and is pale: the water, the shore, the crop, the
/// ruin. These are the only verticals, and what they have to do is cut
/// a gold field with a dark line. Green enough to be a tree when you
/// stand under one.
pub const CYPRESS: Vec4 = vec4(0.19, 0.27, 0.14, 1.0);

/// Sand the water has been over, along both of spec 0133's shores.
///
/// Darker and a shade cooler than `SHORE`, which is what wet sand is.
/// Not much darker: a hard dark band is a painted line, and the thing it
/// has to stop being is a line.
pub const WET_SAND: Vec4 = vec4(0.63, 0.61, 0.56, 1.0);

/// The wheat that grows on spec 0133's shores. Spec 0334.
///
/// **Gold, and all of the gold is here.** `elysium::ears` draws the
/// stalks in grey for `field::TURF`'s reason: a picture written in gold
/// and then multiplied by a gold tint is a chroma squared, and what that
/// costs is a crop that cannot take the colour of the sky over it. Under
/// an hour picked for its sky, that is the whole of what the crop is for.
///
/// Warmer than `FIELD_TUFT` and much lighter, since that is a khaki
/// summer grass with the sun on it and this is a crop at the end of the
/// year with the sun behind it.
pub const ELYSIUM_WHEAT: Vec4 = vec4(2.40, 1.60, 0.55, 1.0);

/// How tight the highlight on spec 0133's water is.
///
/// **A pinpoint, like the pond's.** A broad highlight on a hundred and
/// fifty metres of open water with a morning sun is a lit band across the
/// whole of it that turns when you do. The pond draws its surface at 420
/// for the same reason and this is its number.
pub const WET: f32 = 420.0;
/// The stone of spec 0133's colonnade, and the steps it stands on.
///
/// **Its own value against the sand.** The first build drew the columns in
/// `SHORE`, the shore's own colour, so from across the water a row of them
/// was the ground standing up: nothing separated a shaft from the beach
/// behind it. Cooler and a shade lighter, which is quarried stone beside
/// sand and is also the only thing here that is not warm.
///
/// **Its doc had been a hundred lines away from it**, left stranded over
/// `ELYSIUM_HILL` when that was written in under it, and found when that
/// constant came out on 2026-12-22. The second one of these in a day: see
/// `sky::PUFF_ALPHA`.
pub const RUIN: Vec4 = vec4(0.87, 0.86, 0.83, 1.0);
/// And what is in shadow under it: the steps, the bases, the fallen drums.
///
/// One value and not a second colour. A step reads by the line between its
/// faces, and that line only exists if the two are not the same.
pub const RUIN_SHADE: Vec4 = vec4(0.71, 0.70, 0.67, 1.0);
/// The ruined hall on the terrace, spec 0303.
///
/// **Its own and not `RUIN_SHADE`**, which is the colonnade's shadowed
/// stone across the water. Those two happen to be near each other and
/// are answers to different questions: that one is marble in the sun of
/// spec 0133's place, this is ashlar that has stood in this weather
/// long enough to lose a roof. `tests::neither_place_can_see_the_other`
/// tells the two places apart by what their stone is wearing, so one
/// constant for both put the hall in the colonnade's count.
///
/// Warmer and a shade darker, which is what a thousand years of this
/// field's rain does to a wall that nobody has washed.
pub const WEATHERED: Vec4 = vec4(0.66, 0.645, 0.60, 1.0);
/// The dark that opens in the glass while spec 0133's crossing runs.
///
/// **Not quite nought in any channel.** Pure black takes the ambient and
/// the sun to nothing and reads as a hole cut in the frame, which is a
/// rendering fault rather than a thing in the room. A hair above it keeps
/// the sphere's own shading, so the rim of the dark is a rim and not an
/// edge.
pub const HORIZON: Vec4 = vec4(0.012, 0.010, 0.018, 1.0);
/// **Blue like the pool since 2026-11-28, and still its own number.** The
/// two waters are lit the same way now and sit six metres apart, so a tub
/// holding green water beside a blue pool reads as two different liquids.
/// Kept separate because they are not the same question: this one is hot,
/// blown and half a metre deep, so it holds more of its own colour.
///
/// **Milky from 2026-12-08 to 2026-12-30, and no longer.** Jake, of the
/// tub with its crust on: *this looks terrible*, and what it looked like
/// was pack ice, a white sheet with black leads through it. The cause was
/// named as clear water and the fix was to wash the colour out, nearly to
/// grey. What was actually wrong is in the second half of that sentence:
/// *over an unlit basin.* The tub's lamps were two rows down its long
/// walls reaching four metres in a tub eighteen across, so the middle of
/// it had no light at all, and a washed colour only hid that.
///
/// Spec 0386 lit the basin, and a lit one can hold its colour. Jake,
/// 2026-12-30, of the pale version beside the pool: *the pool reflects the
/// colors of the lighting of the room but not the tub.* It could not. A
/// surface this close to grey comes back grey whatever falls on it, which
/// is the other half of why the pool takes the room and this did not.
pub const WATER_HOT: Vec4 = vec4(0.10, 0.46, 0.62, 0.88);
/// The sauna's glass, and the steam over hot water.
///
/// Both lean on spec 0018: alpha under one, drawn after everything solid. The
/// glass is barely tinted, because a sauna door is clear and what makes it read
/// as glass is the frame round it and the shine on it rather than its colour.
pub const SAUNA_GLASS: Vec4 = vec4(0.80, 0.86, 0.84, 0.26);
pub const SAUNA_FRAME: Vec4 = vec4(0.52, 0.37, 0.21, 1.0);
pub const STEAM: Vec4 = vec4(0.94, 0.95, 0.96, 1.0);

/// The foam standing on the hot tub.
///
/// Whiter than the steam and faintly warm, because it is water broken into
/// air rather than air carrying water: what you see is a great many
/// surfaces at once, and that is near enough white. The lamp under the tub
/// is blue, so a neutral white sat cold on it and read as ice.
pub const FOAM: Vec4 = vec4(1.55, 1.56, 1.60, 1.0);

/// The sign over the door to the baths: glazed tile, a border round it, and the
/// name cut into it dark. Not neon, which is the hall, and not a painted plank,
/// which is the nook.
pub const BATHS_TILE: Vec4 = vec4(0.86, 0.88, 0.86, 1.0);
pub const BATHS_EDGE: Vec4 = vec4(0.33, 0.47, 0.50, 1.0);
pub const BATHS_LETTERS: Vec4 = vec4(0.13, 0.26, 0.30, 1.0);

/// And the door itself, which is a door between two rooms and made of what a
/// door is made of.
pub const BATHS_DOOR: Vec4 = vec4(0.36, 0.24, 0.15, 1.0);

/// And its glass, which is frosted rather than clear: you can see there is a
/// lit room through it and not what is in the room, which is the whole of what
/// a bathroom door's glass is for. Thicker than the sauna's, since frosting is
/// what stops you seeing through.
pub const FROSTED: Vec4 = vec4(0.80, 0.86, 0.85, 0.62);

/// The tiling and the fittings in the baths, per spec 0008.
///
/// Glazed tile is not plaster: it is darker, greener and it shines, which is
/// the difference between a bath house and a corridor.
pub const SPA_DADO: Vec4 = vec4(0.40, 0.56, 0.57, 1.0);
pub const SPA_BAND: Vec4 = vec4(0.20, 0.38, 0.42, 1.0);
pub const SPA_PIER: Vec4 = vec4(0.68, 0.66, 0.62, 1.0);
pub const SPA_INLAY: Vec4 = vec4(0.30, 0.44, 0.47, 1.0);

/// The ceiling's hanging work, which is the band's colour lifted most of the
/// way to the plaster it hangs under.
///
/// Not the band's own colour, which it was. A rib is a long shallow edge seen
/// at a glancing angle, the worst case there is for drawing a straight line on
/// a grid of pixels: the boundary can only sit on whole pixels, so it runs
/// flat for five and drops one, and multisampling shades the one pixel at each
/// drop and cannot move the boundary. At the band's contrast against plaster,
/// a jump of about forty of two hundred and fifty five, that run and drop is a
/// staircase you cannot stop seeing, and eight samples a pixel took eight per
/// cent off it.
///
/// So the rib gives up contrast instead. The staircase is still there and
/// there is not enough difference across it left to read.
pub const SPA_RIB: Vec4 = vec4(0.47, 0.58, 0.60, 1.0);

/// Cut stone for the plinths, the seat and the fountain's basin, terracotta for
/// the urns, and brass for everything a hand would touch.
pub const SPA_CUT: Vec4 = vec4(0.78, 0.75, 0.70, 1.0);
pub const SPA_URN: Vec4 = vec4(0.56, 0.32, 0.22, 1.0);

pub const SPA_LAMP: Vec3 = glam::vec3(0.86, 0.94, 1.0);
/// What the water itself throws, which is the pool's own green.
pub const SPA_GLOW: Vec3 = glam::vec3(0.42, 0.95, 0.82);

/// And the lens of a light set into the pool's wall, under the water. Spec
/// 0082.
///
/// **Past one, because it is the source and not a thing lit by one.** The
/// colour is an unclamped multiplier, so this glows with no light on it,
/// which is what the neon sign at 3.2 is for. Lower than the neon: a pool
/// light seen through a metre of water is bright and not blinding, and the
/// water takes its own share on the way out.
pub const POOL_LENS: Vec4 = vec4(4.60, 5.40, 6.00, 1.0);

/// The rays standing over each pool light, per `spa::ray_mesh`.
///
/// **Past one, like the lens it stands on.** Colour is an unclamped
/// multiplier here, which is how a thing reads as light rather than as
/// paint, and a ray that only ever reached one would be a grey smear in a
/// room this dark. Quieter than the lens itself, because the lens is the
/// source and the ray is what the water and the air make of it.
///
/// **And its alpha is under one, which is not a detail.** The engine reads
/// translucency off the material's alpha alone, per `Instance::is_translucent`,
/// and never off the picture's. At a flat one the star went in the opaque
/// bracket and drew as a solid white cut-out of itself: the whole shape of
/// a flare is in the alpha of `spa::ray_picture`, and none of it reached
/// the screen.
pub const POOL_RAY: Vec4 = vec4(2.20, 2.90, 3.70, 0.95);
pub const SAUNA_LAMP: Vec3 = glam::vec3(1.0, 0.68, 0.34);

pub const SIGN_BOARD: Vec4 = vec4(0.20, 0.09, 0.07, 1.0);
pub const SIGN_GILT: Vec4 = vec4(0.70, 0.55, 0.26, 1.0);
pub const SIGN_CHAIN: Vec4 = vec4(0.22, 0.21, 0.23, 1.0);

/// The lettering, which is a shade over one so it carries from the far end of
/// the hall. Over one and no further: the cabinets' bands are at 3.2 and that
/// is neon, which is the one thing this sign is not.
pub const SIGN_LETTERS: Vec4 = vec4(1.35, 1.06, 0.50, 1.0);

/// The nook's floor of boards, under the rug. Spec 0006.
///
/// Darker than the panelling and warmer than the benches, so the room has a
/// floor, a dado and a worktop and they read as three different woods rather
/// than as one wood lit three ways.
pub const BOARDS: Vec4 = vec4(0.30, 0.19, 0.12, 1.0);

/// The globe: its stand and the meridian ring round it. Spec 0006.
///
/// Brass, because that is what they are made of, and because the nook is
/// otherwise steel and dark wood and the globe is the one thing in it that is
/// meant to be looked at rather than worked.
pub const GLOBE_STAND: Vec4 = vec4(0.62, 0.48, 0.22, 1.0);
pub const GLOBE_RING: Vec4 = vec4(0.78, 0.62, 0.30, 1.0);

/// The ball and chain: the gantry it hangs from, the chain, the ball, the brick
/// and the tray it all stands in. Spec 0006.
///
/// The chain, the ball and the brick are the example's own three colours, so
/// the model on the bench and the full size one in its own window are the same
/// thing to look at.
pub const GANTRY: Vec4 = vec4(0.34, 0.33, 0.30, 1.0);
pub const CHAIN: Vec4 = vec4(0.42, 0.44, 0.50, 1.0);
pub const WRECKING_BALL: Vec4 = vec4(0.30, 0.31, 0.36, 1.0);
pub const BRICK: Vec4 = vec4(0.70, 0.56, 0.38, 1.0);
pub const TRAY: Vec4 = vec4(0.19, 0.20, 0.23, 1.0);

/// A bench and its legs, and how thick its top is. Spec 0006.
///
/// Warmer than the cabinets, which are cool grey, because a bench is furniture
/// you lean on rather than a machine you feed.
pub const BENCH: Vec4 = vec4(0.46, 0.33, 0.24, 1.0);
pub const BENCH_ON: Vec4 = vec4(0.72, 0.54, 0.34, 1.0);
pub const BENCH_LEG_LOOK: Vec4 = vec4(0.24, 0.23, 0.26, 1.0);
pub const BENCH_TOP: f32 = 0.09;
pub const BENCH_LEG: f32 = 0.07;

pub const PLINTH: Vec4 = vec4(0.34, 0.33, 0.36, 1.0);

/// What the carpet is multiplied by, and the lid over the room.
///
/// The floor is a texture now, so this is a tint on it rather than its colour,
/// and it is near white so the carpet comes through as it was woven. The
/// ceiling is darker than anything else, which is where a dim room's light
/// does not reach.
pub const CEILING: Vec4 = vec4(0.09, 0.08, 0.10, 1.0);

/// The grid hung under it: the bars, and the tile behind them. Spec 0012.
///
/// The bar is darker than the tile and the tile is lighter than the lid, so
/// what you see is a lattice of dark lines running away down the aisle. Both
/// a shade off the lid itself, which is still what shows through where a
/// tile is missing.
/// What a collider is outlined in, per spec 0013.
///
/// Cool and past white, against a building lit warm by everything in it, so
/// an outline is never mistaken for a thing that is actually there.
pub const SOLID: Vec4 = vec4(0.0, 1.6, 0.9, 1.0);

/// What a patch of two fighting faces is outlined in, per spec 0048 of the
/// engine.
///
/// Hot where `SOLID` is cool, so the two debug lists are never read as one.
/// Both are past white for the same reason: nothing in the building is this
/// colour, so neither can be mistaken for something that is really there.
pub const FIGHTING: Vec4 = vec4(1.8, 0.2, 0.9, 1.0);

/// What every mesh in the frame is traced in, per spec 0153 of the engine.
///
/// Green, and past white like the other two, so the three debug views can
/// all be up at once and still be told apart: `SOLID` is what you can walk
/// into, `FIGHTING` is where two faces share a plane, and this is what is
/// actually being drawn.
///
/// Green because the other two took the cool and the hot ends and this is
/// the one left that nothing in the building is. The arcade's neon is warm,
/// the sky is blue, and the only green here is the garden's leaves and
/// Elysium's cypresses, both of which sit well under one.
pub const WIREFRAME: Vec4 = vec4(0.2, 1.8, 0.4, 1.0);

pub const CEIL_BAR: Vec4 = vec4(0.055, 0.050, 0.065, 1.0);
pub const CEIL_TILE: Vec4 = vec4(0.150, 0.145, 0.165, 1.0);

/// How tight a highlight a matte surface gets.
///
/// Shininess is the power the half vector is raised to, so a small number is a
/// highlight spread over everything. The carpet went down at 4.0 and its dark
/// ground came back pale grey, because every texel of it was catching the sun.
pub const MATTE: f32 = 64.0;

/// For things that do not shine at all.
///
/// Shininess is a power, so a bigger number is a smaller highlight, and 64 is
/// small and bright: a hot spot. On a cask that is varnish. Oak does not do
/// that, and neither does stone.
pub const DULL: f32 = 900.0;

/// For cloth and skin, which have no highlight at all.
///
/// **A tight spot is still a bright spot.** `DULL` only makes the highlight
/// smaller, and a small one at full strength sliding over anything curved is
/// a bead of plastic: Jake, 2026-11-09, the figure is too reflective, it
/// looks like plastic. The engine reads nought as no highlight rather than
/// as the broadest one there is.
pub const NO_SHINE: f32 = 0.0;

/// A mesh in a flat colour, on a surface this building has not chosen.
///
/// `Scene::push_colored` hands out the engine's default of 32, which spec
/// 0012 calls neither mirror nor chalk and which is right for a game that
/// wants shape out of a few boxes. This is not that game. A building is
/// plaster, carpet, oak and tile, and 196 surfaces took that 32 without
/// anyone picking it: the hall's ceiling rippled, the nook's floor read as a
/// skating rink, and the poolside caught the sun in patches.
///
/// So nothing here shines unless it says so. `push_material` is still the way
/// to say so, and the four constants above are what to say.
/// The enamel a fitting's shade is painted. Spec 0385.
///
/// **Its own number and not the cloth's**, which it equals today. The baize
/// is what you play on and this is what the room's lamps hang in: two
/// questions with the same answer, and the test is whether they would still
/// agree if one of them changed. Jake, 2026-12-30, having seen it: *keep the
/// green.*
pub const SHADE_BODY: Vec4 = vec4(0.10, 0.42, 0.22, 1.0);

/// How much of a shade's own depth its glass is, and how much of its
/// footprint. Spec 0385.
///
/// A third of the depth leaves the glass a lip rather than a slab, and
/// seven eighths of the footprint leaves the shade's rim standing round it
/// on all four sides.
pub const GLASS_OF_A_SHADE: f32 = 0.30;
pub const GLASS_INSIDE: f32 = 0.88;

/// Where a shade's glass sits, given where the shade is and how big it is.
/// Spec 0385. Returns its middle and its size.
///
/// **Under the shade and not in its face.** Two faces in one plane fight,
/// which this building has met eight times. The glass's top is a fifth of
/// its own depth up inside the body and its bottom hangs proud below, so no
/// pair of faces is coplanar and none of the body's underside is left
/// showing round it.
///
/// **Proportions and not lengths.** These shades run from the sconce's 9 cm
/// to the table lamp's 50, and a clearance that suits one disappears in the
/// other.
pub fn glass_of(at: Vec3, size: Vec3) -> (Vec3, Vec3) {
    let deep = size.y * GLASS_OF_A_SHADE;
    let under = at.y - size.y * 0.5 - deep * 0.2;

    (
        glam::vec3(at.x, under, at.z),
        glam::vec3(size.x * GLASS_INSIDE, deep, size.z * GLASS_INSIDE),
    )
}

pub trait Plain {
    fn push_plain(&mut self, mesh: MeshId, transform: &Transform, colour: Vec4);

    /// A fitting: a thing with light of its own, drawn as one. Spec 0105 of
    /// the engine gave instances a `glow`, and this is the building's way of
    /// saying a shade is the lamp and not a pale box near it.
    fn push_fitting(&mut self, mesh: MeshId, transform: &Transform, colour: Vec4);

    /// A shade with its glass under it, which is what a fitting actually is.
    /// Spec 0385.
    fn push_shade(&mut self, mesh: MeshId, at: Vec3, size: Vec3, lit: Vec4);
}

impl Plain for Scene {
    fn push_fitting(&mut self, mesh: MeshId, transform: &Transform, colour: Vec4) {
        self.push_glowing(mesh, transform, colour, NO_SHINE, GLOWS);
    }

    /// **The body takes the room's light and only the glass gives any.**
    ///
    /// A fitting drawn as one glowing box is a white card: `fitting` puts
    /// every channel past one for every lamp in the building, so all three
    /// clamp together and what is left has no colour and no shape. Jake,
    /// 2026-12-30, of the lamp over the billiards table, which from the end
    /// of the room lines up with the doorway and reads as part of it.
    ///
    fn push_shade(&mut self, mesh: MeshId, at: Vec3, size: Vec3, lit: Vec4) {
        self.push_plain(mesh, &Transform::at(at).with_scale(size), SHADE_BODY);

        let (glass, big) = glass_of(at, size);
        self.push_fitting(mesh, &Transform::at(glass).with_scale(big), lit);
    }

    fn push_plain(&mut self, mesh: MeshId, transform: &Transform, colour: Vec4) {
        self.push_material(mesh, transform, colour, NO_SHINE);
    }
}

/// The garden, per spec 0010.
///
/// The sky is past one in every channel, which is how this engine says a thing
/// is lit rather than being lit: a storm is the brightest surface in the
/// building and nothing is shining on it. Neon is 3.2 and this is nearer to
/// daylight coming through cloud, so it is gentler than that and still over
/// the line.
pub const SKY: Vec4 = vec4(1.35, 1.40, 1.52, 1.0);

/// What a strike adds to the sky's own multiplier. Spec 0016.
///
/// Enough to take the cloud deck white at the top of a near flash, from
/// 0.06 at midnight or 1.5 at noon, so that what you see is the cloud's own
/// shape blown out rather than the sky merely getting lighter. Blue-white,
/// because a flash is twenty thousand kelvin against daylight's six.
pub const FLASH_SKY: Vec3 = vec3(2.6, 2.7, 3.2);

/// And the bolt itself, per spec 0348.
///
/// Brighter than the cloud it comes out of, because it is the thing that
/// lit the cloud. `FLASH_SKY` takes the deck white at the top of a near
/// flash, and the channel has to stand out against a deck that is already
/// white, so it is over that again and bluer: the colour is what it looks
/// like rather than what it measures, as everywhere else here.
pub const BOLT: Vec3 = vec3(4.4, 4.6, 5.4);

/// Blue-white, and brighter than the sun it is added to.
///
/// A flash is 20,000 K or so against daylight's 5,800, which is why a
/// photograph of a lit room during one comes out blue. The number is what it
/// looks like rather than what it measures: the engine's light is a colour and
/// a strength, and this is the colour.
pub const FLASH_LIGHT: Vec3 = vec3(0.82, 0.88, 1.0);
pub const FLASH_STRENGTH: f32 = 3.4;

/// The gravel, which is pale stone, and the wall behind it, which is the
/// weathered plaster of a garden wall rather than the hall's.
pub const GRAVEL: Vec4 = vec4(0.78, 0.76, 0.70, 1.0);
/// The sun's own face, per spec 0015.
///
/// Past white on every channel, so the ball glows with no light on it. A sun
/// lit by its own lamp from the inside is a grey ball with a bright room
/// round it, which is the wrong way round.
/// The line in the corner, and the wink under the sight.
///
/// Here rather than in `main`, because the test that checks they fit on their
/// plates was holding its own copy of both and the two would have come apart
/// the first time either changed.
///
/// Two lines and not one. The building's line offers to work the toy you are
/// looking at, and in the room behind the wall there are no toys: it was
/// describing somewhere else to somebody standing in a solar system, and not
/// saying the one key that room has. A line about a room should be true in
/// the room you are in.
///
/// Verb first, every clause. The line used to name the key and leave you to
/// work out what to do with it: "WASD and the mouse to get about", "Arrow
/// keys look around". Told what to press and then what it does, a line reads
/// as instructions; told the other way round it reads as a description of a
/// machine.
///
/// **And it works what you are looking at, not the toy.** Spec 0376.
/// Jake, having taken the word off the card: *yeah change HELP too.*
/// Chess is a game and the gallery is exhibits, and one word over all of
/// them is a word that fits none. This line is the one place in the
/// building that cannot be specific, since it is drawn before you have
/// walked up to anything, so it names no kind at all rather than the
/// wrong one.
pub const HELP: &str =
    "Use WASD and the mouse to get about. Hold Shift to run, Space to jump. Press the arrow keys to look around, or to work what you are looking at. Press Escape to quit.";
pub const SYSTEM_HELP: &str =
    "Use WASD and the mouse to get about. Hold Shift to run. Press L to switch modes. Press Escape to quit.";
pub const WINK: &str = "If you know, you know. If you don't, play with one.";

/// Spec 0021's eight rooms, which have no toys in them and one thing to do.
///
/// The building's line offers to work the toy you are looking at, and in here
/// there is nothing to look at but the room. It also said nothing at all
/// about the one fact a person needs, which is that the walls are the way
/// out.
///
/// **And it names no key.** Spec 0378. It named WASD, the mouse and
/// Escape in a sentence with three facts about the room threaded through
/// it, which is the shape spec 0376 took apart twice for the chess board:
/// a sentence naming keys is one the reader has to unpick into keys. What
/// is left is the three facts, and the clause *so walk at the one you
/// want* is a row on the card now.
pub const TESSERACT_HELP: &str =
    "Each wall shows what stands in the room through it. The four squares in your hand are those four walls, with the one in front of you on top. The floor is the room you came from.";

// **And no line at the plinth, since spec 0378.** `TESSERACT_LEAVING` read
// "Press Enter to leave." within reach of it, and its reason for existing
// was that inside the tesseract `what_i_see` gives nothing, so the sight
// carries no prompt, which is the half of the building that would have said
// it anywhere else. The card over the corner is that half now, and a room
// naming Enter in two places in one frame is the fault spec 0376 found in
// the dive's plaque and spec 0377 on the plinth plates.

/// What it says once the far cell has been stood in.
///
/// The room had no way of telling you that you had done the thing it is for,
/// which is most of why it read as somewhere to wander rather than somewhere
/// to be. Spec 0021: reach the cell opposite the one you came in by, then get
/// back to the plinth, which you cannot do by turning round.
pub const TESSERACT_DONE: &str =
    "You have stood in kata, as far from ana as this room goes. Walk back three rooms, and not the way you came.";
/// What the solar system owns up to, under its help line.
///
/// Not an instruction, so not verb first. A model this size cannot be honest
/// about sizes and distances at once, and a model that is dishonest without
/// saying so is a lie rather than a scale.
pub const SYSTEM_NOTE: &str =
    "This sun is two fifteenths of its real size. Any bigger and Mercury would be inside it.";

/// The way out of the solar system, and the housing it sits in.
///
/// Green, which is what an exit sign is everywhere, and past white so it
/// carries itself across a hundred and fifty nine metres of dark room without a lamp of
/// its own. The housing is nearly black, so what you see from the far end is
/// the word and not a panel.
pub const EXIT: Vec4 = vec4(0.3, 4.4, 1.1, 1.0);
pub const EXIT_HOUSING: Vec4 = vec4(0.04, 0.07, 0.05, 1.0);

pub const SUN_FACE: Vec4 = vec4(9.0, 6.4, 3.2, 1.0);

/// The tightest highlight in the building, for the surfaces of the room
/// behind the wall.
///
/// **Not the absence of one, which is [`NO_SHINE`].** Nine things out in
/// the field asked for this under comments saying no highlight at all, and
/// what a few thousandths of a degree does on a flat plane is nothing
/// anybody ever found. On a ball it is one bright point that slides over
/// the grass as the sun or your eye moves, and on scattered things it is a
/// field of them lighting and going out as you walk. Jake, 2026-12-01: the
/// specular highlights running the globe. Reach for `NO_SHINE` when the
/// answer is none.
///
/// The shader adds the highlight on top of the surface rather than
/// multiplying it in, so a floor as near black as that one still takes a full
/// white hot spot. At `DULL` the sun laid a flame down the floor under every
/// planet, and at six thousand it still laid a thin one: the lobe is about a
/// degree across there, and a degree on a floor you are looking along is
/// metres. A quarter of a million is a few thousandths of a degree, which
/// among stars is a star.
pub const VOID: f32 = 250_000.0;

/// What the star pictures are multiplied by, per spec 0015.
///
/// Past one, so a star carries its own light. A star lit by the sun at the
/// middle of the room would be brightest near the sun and dark at the far
/// wall, which is the opposite of a sky.
pub const STARS: Vec4 = vec4(1.6, 1.6, 1.7, 1.0);

/// What a world's picture is multiplied by, and what Saturn's rings are.
///
/// Near white: the pictures carry the colour, and the one thing a planet must
/// not have is a tint that is not its own.
pub const WORLD: Vec4 = vec4(1.0, 1.0, 1.0, 1.0);

/// A tint that tints nothing, for a surface whose picture already is the
/// colour. Spec 0118's kerbs are drawn through a strip of one colour a
/// span, and anything but white here would be the building having a
/// second opinion about what the cellar looks like.
pub const AS_PAINTED: Vec4 = vec4(1.0, 1.0, 1.0, 1.0);

/// What a body's name is multiplied by, per spec 0015.
///
/// Past one, so it carries its own light the way the exit and the neon do. A
/// name is a thing somebody put there and not a thing the sun is shining on,
/// and out past Uranus there is not much sun left to shine on it.
///
/// Warm, and that is not a taste either: `FILL` is blue, so a name with three
/// equal numbers in it comes out of the fill blue. These three are the ones
/// that leave it near white once the fill has had its way, with the sun's own
/// lamp adding a little more to the ones near the middle.
pub const BODY_NAME: Vec4 = vec4(5.4, 4.8, 3.6, 1.0);
pub const RING: Vec4 = vec4(1.0, 0.98, 0.94, 1.0);

pub const GARDEN_WALL: Vec4 = vec4(0.44, 0.43, 0.40, 1.0);

/// What the garden's plaster is multiplied by.
///
/// Near white, because the picture carries the colour and this is a tint on
/// it. A colour of its own here and the stains come back as one stain in two
/// shades.
pub const GARDEN_PLASTER: Vec4 = vec4(0.96, 0.95, 0.93, 1.0);

/// And what the same plaster is multiplied by on the garden's own side
/// of its wall.
///
/// **The garden had no colour, and it was the walls.** Everything in
/// there is considered: pale raked gravel, near-black set stones, yellow
/// green moss thickest where the wall meets the ground, a bamboo screen,
/// a stone lantern. Two walls three storeys high fill most of every
/// frame of it and both were the building's own lime, so what you saw
/// was a grey box with some good things on the floor of it.
///
/// An earthen wall, which is what encloses a garden of this kind
/// anywhere it is actually built: clay rendered on, a tiled cope over
/// it, warm where everything inside is cool or dark. The gravel reads
/// pale against it, the rocks read black, the moss reads green and the
/// bamboo reads at all.
///
/// **Inside only.** `field::wall` draws the same wall from the approach
/// and keeps the lime, because from out there it is the building's
/// boundary rather than the garden's room. A wall rendered differently
/// on its two sides is what a garden wall is.
pub const GARDEN_EARTH: Vec4 = vec4(0.84, 0.68, 0.50, 1.0);

/// The clay tiles capping the garden's walls.
///
/// Dark and barely warm, so the cap reads as a line against the sky rather
/// than as more wall. A temple wall's tiles are nearly black when they are
/// wet and this garden's sky is a weather sky.
pub const GARDEN_COPE: Vec4 = vec4(0.15, 0.145, 0.155, 1.0);

/// What the moss picture is multiplied by.
///
/// Near white, like the plaster's: the picture carries the colour and the
/// ragged edge, and a colour of its own here flattens both.
pub const GARDEN_MOSS: Vec4 = vec4(0.95, 1.0, 0.92, 1.0);

/// The bamboo of the screen along the west wall, and the rope that lashes it.
pub const BAMBOO: Vec4 = vec4(0.52, 0.49, 0.26, 1.0);
pub const BAMBOO_ROPE: Vec4 = vec4(0.14, 0.13, 0.12, 1.0);

/// The pond, the stone round it, and what grows in the garden.
///
/// The water is darker than the baths', which is a lit pool with a tiled
/// floor. This one is rainwater under a storm, and what it mostly does is
/// hold the sky.
///
/// See-through, which it was not. Opaque it is a sheet of slate with a kerb
/// round it, and everything a pond is for is under it: there is no point
/// putting fish in a pond you cannot see into. Short of clear, because this is
/// rainwater and not a swimming bath, so the deepest koi is a shape going by
/// and the shallowest is a fish.
pub const POND: Vec4 = vec4(0.16, 0.23, 0.26, 0.78);

/// What a koi's skin is tinted by, which is as near nothing as this engine
/// gets. The patching is painted into the texture, so a tint here is a fish
/// seen through coloured glass.
pub const KOI: Vec4 = vec4(0.96, 0.94, 0.92, 1.0);

/// The bed of the pond, which is silt and not stone.
///
/// Cut from the same grey as the kerb, a pale floor under see-through water is
/// a tiled bath with a coping round it, which is what this came out as the
/// first time it was opened up. What is at the bottom of a pond is what has
/// fallen into it.
pub const POND_BED: Vec4 = vec4(0.11, 0.12, 0.09, 1.0);

/// The bank the water is held in, and the stones set round its lip.
///
/// The bank is dark, because what you see of it is the gaps between the stones
/// and a gap wants to read as shadow. The stones are between the bank and the
/// gravel: a pale run of coping is a swimming bath whatever shape it is cut
/// into, and the garden's own stonework is paler still.
pub const POND_BANK: Vec4 = vec4(0.16, 0.16, 0.15, 1.0);
pub const EDGE_STONE: Vec4 = vec4(0.25, 0.245, 0.23, 1.0);
pub const GARDEN_STONE: Vec4 = vec4(0.52, 0.51, 0.47, 1.0);

/// The landing at the top of the bridge, and the parapet round it. Spec 0055.
///
/// **The one thing out there that is not light.** The bridge's own colours
/// are past one and glow with nothing on them, because a rainbow is light
/// rather than paint. This is what the light arrives at, so it is stone, and
/// a glowing platform at the end of a glowing bridge is more bridge.
///
/// Darker than the garden's stonework, which sits in a walled garden at
/// dusk. This stands in open sky twenty-six metres up with nothing shading
/// it, and the garden's value up there is snow.
/// The gantry's timber at the head of the work.
///
/// **Oak and not the stair's walnut.** `GLASS_RAIL` is almost this colour
/// and they have nothing to do with each other: one is a handrail indoors
/// and this is a baulk left out in the weather a thousand metres up.
pub const WORK_TIMBER: Vec4 = vec4(0.40, 0.26, 0.15, 1.0);

/// The fall hanging off its jib.
pub const WORK_FALL: Vec4 = vec4(0.58, 0.55, 0.49, 1.0);

/// And its ironwork: the windlass, the sheave at the jib's tip, the
/// stay off the mast, the crank. Spec 0353.
///
/// **Nearly black, because everything else up here is pale.** The
/// landing is grey stone, the timber is oak and behind the frame is
/// whatever the sky is doing. Iron at any lighter value is read as one
/// more timber, which is the whole of what it must not be: the iron is
/// there to say which parts of this turn.
pub const WORK_IRON: Vec4 = vec4(0.13, 0.13, 0.145, 1.0);

pub const THRESHOLD: Vec4 = vec4(0.30, 0.295, 0.275, 1.0);
pub const THRESHOLD_RAIL: Vec4 = vec4(0.235, 0.23, 0.215, 1.0);

/// And the two materials that punctuate it: a warm stone at the points
/// that carry something, and iron between them.
///
/// **Because one material in one colour has nothing to count along.**
/// Everything out here is the same cool grey from the foot of the deck
/// to the gate, and a surface the eye cannot count along is a surface it
/// reads as one thing however long it is. Jake's photograph of City
/// Creek is the argument: red sandstone piers at intervals, cool
/// concrete between them, black iron spanning pier to pier, and the warm
/// stone only where something stands.
///
/// **Flat and unweathered, which is the half of The Witness worth
/// taking.** No grain, no staining, no wear. Colour carries the material
/// and the edge between two colours carries the form, which is what this
/// engine is good at anyway and what the plaster textures have been
/// quietly working against.
///
/// Warm against everything round it, and dark enough that a pier reads
/// as a solid at dusk rather than as a light.
pub const PIER: Vec4 = vec4(0.34, 0.175, 0.135, 1.0);
pub const PIER_CAP: Vec4 = vec4(0.285, 0.145, 0.112, 1.0);
pub const BALUSTER: Vec4 = vec4(0.055, 0.052, 0.050, 1.0);

/// The stone at the foot of the bridge, and what is cut into it.
///
/// **Cut and then painted, which is what was actually done to them.**
/// Darker letters were tried first, on the reasoning that what you read in
/// a carved groove is its shadow. There is no shadow in a groove here, and
/// at 0.14 against a 0.33 stone under a night field the lettering could
/// not be seen at all: it took turning it scarlet to prove it was being
/// drawn.
///
/// Runestones were painted, commonly in red earth, so the thing that
/// fixes the legibility is also the historical answer rather than a
/// workaround. Muted, because this is weathered pigment in a groove and
/// not a sign.
/// The stone wears `garden::granite`, which carries its own colour, so
/// this is a tint on it rather than the colour itself: a shade under one,
/// because out there at dusk a stone at full value is a lit stone.
pub const RUNESTONE: Vec4 = vec4(0.86, 0.855, 0.84, 1.0);
/// The rubble heaped round its foot, which is the same granite a shade
/// down again. Broken stone shows its fresh faces and ought to read
/// lighter, not darker, but a mound of ninety pieces at the standing
/// stone's own value competes with it, and the thing the eye is meant to
/// land on is the carving.
pub const RUBBLE: Vec4 = vec4(0.70, 0.695, 0.68, 1.0);
/// And the bed of ballast the bridge is founded on, which carries its own
/// shades in its picture and so wants no tint on it at all.
///
/// **White, and `RUBBLE` is not.** That one is a tint on `garden::granite`,
/// which is one grey; `bridge::ballast` gives every stone in the bed a
/// shade of its own and darkens the cracks between them, so anything but
/// white here would be a second opinion laid over a picture that has
/// already answered the question.
pub const BALLAST: Vec4 = vec4(1.0, 1.0, 1.0, 1.0);
/// **Alight, because Jake asked for the runes to glow.** Past one is a
/// thing that burns with nothing on it in this engine, which is what the
/// rainbow and the cellar's neon are, and it is the only way a carving
/// reads at all on a night field.
///
/// **What it comes to on screen, not what it is multiplied by.** See
/// `bridge::alight`, which divides this by the fill the engine is about
/// to multiply it back by. So these are the numbers the heart of the cut
/// reaches at the bottom of the night: red and green over one and blue
/// well under, which is a channel clipping to a hot pale gold rather
/// than to white.
pub const RUNE_CUT: Vec4 = vec4(3.4, 1.9, 0.55, 1.0);
/// And the share of that heat the glow round the cut carries.
///
/// **Because the canvas is eight bits and clips.** Everything past one
/// comes out the same white, so a glow cannot be hot in the middle and
/// its own colour at the edge by brightness alone: at any value that
/// makes the heart burn, the skirt burns the same colour. The hue has to
/// be in the picture rather than in the light, so the carving's texture
/// is white where the chisel went and this where the glow spreads, and
/// the skirt comes out orange under a gold cut. Red earth in a groove,
/// lit from inside, is the stone doing something; a blue-white would be
/// a different object sitting in the same hole.
pub const RUNE_EMBER: Vec3 = vec3(1.0, 0.34, 0.09);
/// How solid the carved face is drawn, which is a hair under solid.
///
/// **Not a look, a pass.** A face drawn at one goes through the engine
/// opaque and the carving is not drawn at all; a hair under one and it
/// reads exactly as it should. Nothing about the carving wants to be
/// see-through, so the number is as close to one as it can be while
/// still being on the right side of it.
pub const RUNE_GLAZE: f32 = 0.96;

/// Valhalla, per spec 0056: its ground, its daubed walls, its thatch, and
/// the warm light out of a door or a window.
///
/// **The light is past one and the walls are not.** Spec 0055's brief is
/// warm light with its source out of frame, so an opening glows with
/// nothing on it the way the neon and the rainbow do, and the walls only
/// take what falls on them. A wall that glows is a lamp.
/// Dark, and darker than it looks like it should be written.
///
/// **A warm pool on pale ground is not a pool.** The first value here was
/// 0.22 and came out as pale grey under the field's dusk, so the light
/// thrown by the doors landed on something already bright and read as
/// nothing at all. The same lesson as the garden's bark, twice in two
/// days: what a colour does here is decided by what is next to it.
///
/// **And a tint on the field's own turf rather than a colour of its
/// own.** Jake, 2026-12-18: *valhalla's ground should read more
/// naturally, not a flat bland color.* It was the only ground in the
/// world drawn as one flat value: the field, the garden's lawn and every
/// kind of land out on the big ball carry `field::turf`, and this ball
/// carries the same picture at the same tile. What is written here is
/// what the grass is lit by, which is why it is a third of
/// `FIELD_GROUND` and greener than it was grey: a dry meadow in full sun
/// against a hill at night under a gold tree.
pub const VALHALLA_GROUND: Vec4 = vec4(0.105, 0.145, 0.085, 1.0);

/// And how tight a highlight it takes.
///
/// **Wet, because wet ground is how the light gets to be looked at.** Spec
/// 0055's brief is warm light with its source out of frame, and the thing
/// that carries it across a picture is the ground giving it back. A
/// smaller number is a broader highlight: this is wide enough to streak
/// under a door rather than to put a dot on the floor.
pub const VALHALLA_WET: f32 = 48.0;

/// What a blade of the grass standing in the yard is lit by.
///
/// **Brighter than the ground it stands in, because it stands up.** The
/// sward is a sheet seen nearly along and takes almost nothing from a sky
/// at this hour; a tuft is a few blades held upright into whatever light
/// there is, which is how you see grass in a field at dusk at all.
pub const VALHALLA_GRASS: Vec4 = vec4(0.165, 0.215, 0.115, 1.0);
pub const VALHALLA_WALL: Vec4 = vec4(0.27, 0.235, 0.195, 1.0);
pub const VALHALLA_ROOF: Vec4 = vec4(0.155, 0.135, 0.115, 1.0);

/// The sill under a stave wall, per spec 0298.
///
/// **Its own number and not the hearth's**, which it was taken from and
/// happens to equal. A warmer hearth is a thing Jake might ask for and a
/// warmer sill is not the same ask.
pub const VALHALLA_SILL: Vec4 = vec4(0.30, 0.295, 0.285, 1.0);

/// Asgard's wall, spec 0304.
///
/// **Paler than anything else up here, because it is new.** The hall is
/// 0.27 and weathers dark under a turf roof; this is dressed stone that
/// went up in one winter and has stood a handful of days. It is also the
/// one thing in the steading seen against gold cloud rather than against
/// the hall, so a tone near `VALHALLA_WALL` would read as a shadow on the
/// sky.
///
/// Warmer than spec 0303's `WEATHERED`, which is the same stonework
/// picture on the terrace a thousand years older and six hundred metres
/// lower, in daylight rather than in glory.
pub const ASGARD_STONE: Vec4 = vec4(0.78, 0.755, 0.70, 1.0);

/// And the sod laid up it, which is the thing the roof actually is.
///
/// **Green, because the courses were the roof's own brown and read as
/// heavy planks.** A turf roof is the hillside carried up onto the
/// building, so this is the field's green pulled down and cooled: darker
/// than `FIELD_GROUND`, which is a dry meadow in full sun, and greener
/// than anything else up here. What stays brown is the pitch under it,
/// which shows in the gap between one course and the next and is the
/// timber the sod is laid on.
pub const VALHALLA_TURF: Vec4 = vec4(0.165, 0.225, 0.115, 1.0);
/// What is burning behind an opening, and the jamb round it.
///
/// **Dimmer than it was, because the lamp outside already lights it.** At
/// 3.4 the panel glowed on its own and then took the spill as well, and a
/// surface past one that is also lit goes white: the hall's door came out
/// a flat white-gold slab with a hot middle, which is a lightbox and not a
/// way in. Over one still, so it carries at night with nothing on it.
///
/// The jamb is the other half of that. An opening with no edge is a panel
/// painted on a wall; a dark reveal round a warm one is a hole with a room
/// behind it.
pub const VALHALLA_LIT: Vec4 = vec4(1.45, 0.82, 0.34, 1.0);
pub const VALHALLA_JAMB: Vec4 = vec4(0.10, 0.085, 0.07, 1.0);

/// And what that light throws on the ground outside it.
///
/// **An opening that glows and lights nothing is a picture of a window.**
/// Spec 0055's brief is warm light with its source out of frame, and the
/// whole of what makes that read is the light landing on something: the
/// ground in front of a door, the wall beside it, whoever is standing
/// there.
/// The gate at the top of the bridge, per spec 0058: its oak and its iron.
///
/// **Darker than the hall it stands in front of.** `VALHALLA_WALL` is
/// 0.27 and is lit from inside; this is the thing between you and that,
/// and what it has to do is read as a shut gate against a lit place. A
/// gate the colour of the hall is a wall with a hall painted on it.
///
/// The iron is nearly black rather than grey. Straps, hinges and a ring
/// on oak are what say castle rather than shed, and at three metres the
/// only thing that carries of them is that they are darker than the
/// boards and run across the grain.
pub const GATE_OAK: Vec4 = vec4(0.185, 0.130, 0.088, 1.0);
pub const GATE_BOARD: Vec4 = vec4(0.150, 0.104, 0.070, 1.0);
pub const GATE_IRON: Vec4 = vec4(0.062, 0.058, 0.055, 1.0);

/// Inside the hall, per spec 0060.
///
/// **Dark, because the ambient in this building is one number
/// everywhere.** At noon the fill is a third of white and it reaches
/// indoors as readily as out, so a pale interior is a flat lit box
/// whatever the fire does. Dark timber takes almost nothing off the
/// fill and everything off the fire, which is the whole of what makes
/// the fire the only thing in the room.
pub const HALL_FLOOR: Vec4 = vec4(0.155, 0.125, 0.098, 1.0);
/// The posts, the beams across them, the rafters and the benches. A
/// shade warmer than the daub round them, so the frame reads against
/// the wall rather than disappearing into it.
pub const HALL_TIMBER: Vec4 = vec4(0.215, 0.158, 0.105, 1.0);
/// The kerb round a fire, the village's well, and the ring on the green:
/// the cold stone of the building.
pub const HEARTH_STONE: Vec4 = vec4(0.30, 0.295, 0.285, 1.0);

/// And the hall's own hearth at Valhalla, which is the warm one.
///
/// **Its own colour because the requirement moved under one of them.**
/// This was `HEARTH_STONE`, which the village's well and the ring on the
/// green wear too, and while the hall's was a kerb three hand widths
/// across that was one stone and one number. Standing the fire on four
/// courses made it the second biggest surface in the room, and a neutral
/// stone takes the hall's blue fill and hands it straight back. Jake,
/// 2026-12-16: *warm the stone.* He asked it of the hearth and not of
/// the well, so the two are written twice now.
///
/// What it changes is where the fire falls: the treads and the rim come
/// out sandstone, and the risers, which face away from it, stay cool.
pub const HALL_HEARTH: Vec4 = vec4(0.405, 0.290, 0.170, 1.0);
/// And the bed of coals under them, which is not the same thing.
///
/// **A surface the fire lights and not a thing that is lit.** Coals
/// written past one came out white and sixteen metres long, which is a
/// lightbox with a hall round it, and `sky::gives_off` could not
/// save it: that divides out the ambient and the three lamps a hand
/// above the bed are not the ambient. A dark red that the fire falls on
/// is what coals are anyway.
pub const HEARTH_COALS: Vec4 = vec4(0.30, 0.075, 0.025, 1.0);
/// And the light it throws: its colour, how hard it burns and how far
/// it carries.
///
/// **Reaching past the hall's own walls on purpose.** Sixteen metres of
/// fire has to light twenty-four metres of room and the underside of a
/// roof six metres up, and a lamp whose range dies at the wall leaves
/// the gables black. What goes through the wall is thrown away by the
/// wall, which is opaque.
/// **Turned right down from the first build.** At 2.6 over fifteen
/// metres, three of these inside a twenty-four metre hall washed every
/// surface in it to cream: the timber, the daub and the roof all came
/// out the same pale colour and the fire was a white slab in the
/// middle of them. A Kinkade is mostly dark. What makes the light read
/// is the falloff, and a lamp that reaches everything has none.
pub const HEARTH_SHADE: Vec3 = glam::vec3(1.0, 0.63, 0.27);
pub const HEARTH_LIT: f32 = 0.62;
pub const HEARTH_REACH: f32 = 9.5;
/// them does not, so the stars burn and the sky stays blue.
pub const NIGHT_BURNS: Vec3 = glam::vec3(1.70, 1.85, 2.60);
/// The village out in the field, per spec 0068, rendered per spec 0123.
///
/// **A render apiece, and the point is that no two neighbours match.** Jake:
/// the village is really drab, steer in the direction of Heidelberg. It was
/// drab by arithmetic rather than by taste, nine colours named for the place
/// and eight of them brown, so a picture of it was a brown street between
/// brown buildings. An Altstadt is ochres, creams, roses and pale greens, one
/// to a house, and a street of one render is a terrace rather than a town.
///
/// Six, because there are seven buildings and six is enough that the one
/// repeat is not a pair standing together. `village::rendered` is what picks
/// from them, so the drawing and any test ask the same thing once.
pub const VILLAGE_RENDERS: [Vec4; 6] = [
    vec4(0.80, 0.67, 0.45, 1.0),
    vec4(0.85, 0.80, 0.67, 1.0),
    vec4(0.77, 0.57, 0.52, 1.0),
    vec4(0.66, 0.70, 0.57, 1.0),
    vec4(0.87, 0.84, 0.77, 1.0),
    vec4(0.83, 0.69, 0.51, 1.0),
];

/// The wall of anything out here that is not a rendered house: the barn.
pub const VILLAGE_WALL: Vec4 = vec4(0.46, 0.385, 0.285, 1.0);

/// And its roof, which is clay tile now rather than timber shingle, so warm
/// red rather than brown. The one hue in the Altstadt that every roof shares,
/// where no two walls do.
pub const VILLAGE_ROOF: Vec4 = vec4(0.55, 0.27, 0.19, 1.0);

/// The red sandstone the castle, the bridge and every Altstadt doorway are
/// built of, which out here is the course at the foot of a rendered wall.
///
/// **A course and not a plinth.** What it is for is that a render running
/// straight into the street looks like a sheet standing in mud; a stone foot
/// is what every one of those houses has and what gives the wall a bottom.
pub const VILLAGE_STONE: Vec4 = vec4(0.52, 0.33, 0.28, 1.0);

/// And the shutters either side of a window, which are the one dark thing on
/// a pale wall and the reason a row of windows reads as a row.
pub const VILLAGE_SHUTTER: Vec4 = vec4(0.26, 0.34, 0.29, 1.0);

/// And the painted surround round a window, which is white on every one of
/// those facades whatever colour the render is.
pub const VILLAGE_SURROUND: Vec4 = vec4(0.90, 0.88, 0.84, 1.0);

/// And the glass itself with nothing lit behind it, which is what a window
/// is in daylight: dark, and giving back a little of the sky.
pub const VILLAGE_GLASS: Vec4 = vec4(0.15, 0.17, 0.21, 1.0);

/// The sawn timber of its fittings: the wagons, the rail, the fences and
/// the well's frame. One colour for all of them, because they are one
/// kind of thing and a village whose cart is a different wood from its
/// fence is a village somebody bought.
pub const VILLAGE_TIMBER: Vec4 = vec4(0.38, 0.30, 0.215, 1.0);

/// Its ironwork, which is the wheel rims, the pot and the well's chain.
/// The beaten earth of the common and the way in off the field, which is
/// what is left of the street's own surface after spec 0123 paved it.
pub const VILLAGE_EARTH: Vec4 = vec4(0.235, 0.195, 0.145, 1.0);

/// The street itself, which is paved now: warm grey setts with a dark joint
/// between them, and the lines the wheels have polished.
///
/// **Setts rather than cobbles, at 0.28.** The street's whole face is one
/// texture 2048 across, because the ruts follow a curve down it in the
/// world's own numbers and a tiled pattern cannot carry that. A texel is
/// 0.028 along, so a cobble the size of a fist would be three texels and
/// read as noise. A market street is laid in squared setts anyway, and those
/// are ten texels across and read as stone.
pub const VILLAGE_SETT: Vec4 = vec4(0.40, 0.385, 0.365, 1.0);
pub const VILLAGE_JOINT: Vec4 = vec4(0.085, 0.080, 0.075, 1.0);

/// The ruts, which on a paved street are not worn into it but polished
/// along it: the same stone, darker and smoother, where the wheels run.
pub const VILLAGE_RUT: Vec4 = vec4(0.25, 0.24, 0.23, 1.0);

/// The grit of the way there out of the gap: the chips themselves, and the
/// earth they are trodden into.
///
/// **Not the setts and not the earth either.** The street is dressed stone
/// laid by somebody; this is what a track across a field is surfaced with
/// when it is surfaced at all, which is whatever stone was going, broken
/// small. Paler and browner than the setts, because it is unwashed and
/// never cut, and the earth between it is `VILLAGE_EARTH` a shade darker:
/// ground that is walked on is ground that nothing grows in.
pub const VILLAGE_GRIT: Vec4 = vec4(0.33, 0.305, 0.265, 1.0);
pub const VILLAGE_GRIT_EARTH: Vec4 = vec4(0.205, 0.170, 0.125, 1.0);

/// And a cabin's door, a shade darker than the boards round it so it reads
/// as an opening rather than as a panel.
pub const VILLAGE_DOOR: Vec4 = vec4(0.235, 0.175, 0.125, 1.0);

pub const VILLAGE_IRON: Vec4 = vec4(0.115, 0.115, 0.125, 1.0);

/// A sack of feed off the wagon. Spec 0079.
///
/// **Paler than anything else out here**, because it is the one thing in
/// this village that is cloth rather than timber, earth or iron, and a
/// sack the colour of the street is a lump on the street.
pub const VILLAGE_SACK: Vec4 = vec4(0.44, 0.405, 0.305, 1.0);

/// And the water in the trough and the well, which gives back the sky
/// rather than having a colour of its own.
pub const VILLAGE_WATER: Vec4 = vec4(0.13, 0.17, 0.21, 1.0);

/// A horse. Two of them stand at the rail, per spec 0068.
pub const HORSE_COAT: Vec4 = vec4(0.235, 0.145, 0.095, 1.0);
pub const HORSE_MANE: Vec4 = vec4(0.09, 0.062, 0.045, 1.0);

pub const VALHALLA_SPILL: Vec3 = glam::vec3(1.0, 0.72, 0.38);
pub const VALHALLA_SPILL_LIT: f32 = 3.1;
pub const VALHALLA_SPILL_REACH: f32 = 14.0;
pub const BARK: Vec4 = vec4(0.27, 0.21, 0.17, 1.0);

/// The set stones, which are darker than anything else out here.
///
/// A rock reads against the gravel or it does not read. Cut near the kerb's
/// grey it is a lighter patch of floor; what every one of these gardens does
/// is put something nearly black on something nearly white.
pub const ROCK: Vec4 = vec4(0.21, 0.20, 0.19, 1.0);

/// The bed of Elysium's crossing, per spec 0345.
///
/// **Between the dry beach and the wet band at its edge.** `WET_SAND` is
/// the strip the water has just left, which is the darkest sand out
/// here; under the water the same sand has a third of the light taken
/// out of it again before you see it, and tinted at the waterline's own
/// number the crossing read as a mud floor between two pale banks.
pub const BED_SAND: Vec4 = vec4(0.74, 0.71, 0.65, 1.0);

/// The stones lying in Elysium's crossing, per spec 0345.
///
/// **Not the garden's, which is nearly black.** A set stone reads against
/// raked gravel by being the darkest thing in the room; this one is under
/// a third of a metre of water that takes a third of the light out of it
/// before you see it at all, and nearly black under water is a hole in
/// the bed. Wet and brown, which is what a stone a river has been over
/// looks like.
pub const RIVER_STONE: Vec4 = vec4(0.46, 0.42, 0.36, 1.0);

/// The space behind the wall, per spec 0011: its floor, its walls and the
/// columns holding its lid up.
///
/// All near enough one colour, and that is the point. Every other room in here
/// is told apart from the next by what it is made of; this is told apart by
/// having nothing to tell apart.
///
/// Very dark, and darker than looks right written down. The sun and the fill
/// are the whole building's and reach in here too, so a surface that is merely
/// dim comes out as a lit floor running away to a lit horizon, which is a car
/// park rather than a thing you have found. At a twentieth the lamps are the
/// only light that does anything and everything past them is black.
///
/// The columns a shade off the walls and no more. Picked out, they are
/// furniture.
/// The plate behind the lines of text at the top left.
///
/// The text is drawn straight over whatever the room is doing, and the room is
/// sometimes a neon sign four feet from your face. White on cyan is not
/// readable, and which bit of the building happens to be behind a line of help
/// is not something the help can know.
///
/// Dark and see-through, so it is a shade over the room rather than a bar
/// across it. Black rather than grey, because grey at this alpha over a dark
/// room is a grey box and over a bright one is still grey: black takes
/// whatever is behind it down by the same amount wherever you stand, which is
/// the whole point.
///
/// **The alpha is a measured number and not a chosen one.** Spec 0108. These
/// quads are blended before the frame is tonemapped, so the figure here is
/// not the fraction of the room it takes away: at 0.62 the plate over the
/// nook's table measured 119 against a bare 158, which is a fifth off rather
/// than the two thirds it reads as, and white on it came to 4.5 to one.
/// Jake, playing: the contrast of the text is hard to read. Measured down
/// the range at that one pixel, 0.80 gives 101, 0.90 gives 86 and 0.96
/// gives 73, so it is still a shade at 0.90 and a bar not far above it.
pub const PLATE: Vec4 = vec4(0.0, 0.0, 0.0, 0.90);

/// How much wider and taller the plate is than the words on it.
///
/// Spec 0109 took it from 7 to 14. Jake, playing: more distinct colours and
/// spacing. At 7 the words sat against the edge of their own shade, which is
/// the thing that makes a plate read as a box drawn round text rather than
/// as something the text is sitting on.
pub const PLATE_PAD: f32 = 14.0;

pub const SAYS_AT: Vec2 = vec2(20.0, 20.0);
pub const SAYS_SIZE: f32 = 18.0;

/// What `+` and `-` may take it to, and by how much a press.
///
/// **Because eighteen is right for one pair of eyes and one screen.** Jake
/// asked for the keys. Nine is the smallest that is still a sentence rather
/// than a texture at this face's hinting, and thirty six is where two lines
/// of the corner's own help start eating the window it is drawn over.
///
/// Two points a press, so the span is a dozen presses end to end: fine
/// enough that nobody overshoots the size they wanted and coarse enough to
/// get across it.
pub const SAYS_SMALLEST: f32 = 9.0;
pub const SAYS_LARGEST: f32 = 36.0;
pub const SAYS_STEP: f32 = 2.0;

/// How far apart the lines sit, as a share of the size they are set in.
///
/// Four thirds, which is what the twenty four and the eighteen it replaced
/// came to. A fixed leading cannot follow a size that moves: at nine the
/// lines stood a line and a half apart and at thirty six they overlapped.
pub const SAYS_LEADING: f32 = 4.0 / 3.0;

/// The line spacing at a given size.
pub fn says_line(size: f32) -> f32 {
    size * SAYS_LEADING
}

/// Any other reading in the window, at whatever the corner is set to. Spec
/// 0198.
///
/// **One knob and not five.** `+` and `-` moved the corner alone, so a
/// window set large enough to read had a name under the sight and a frame
/// readout in the bottom corner still at the size they shipped at, and
/// nothing in the game could move those at all. The five sizes here are a
/// hierarchy somebody chose, 22 over 19 over 18 over 15, and the thing
/// worth keeping is the hierarchy rather than the numbers, so each is
/// carried as the share of the corner's own size it always was.
///
/// The sight is not one of them. It is a cross on the middle of the window
/// rather than something to read, and `sight_at` puts the window's middle
/// inside it.
pub fn at_says(size: f32, says: f32) -> f32 {
    size * says / SAYS_SIZE
}

/// Where the nth line of help goes.
/// How far in a line under a heading sits, in the corner's own units.
///
/// **In the position and not in the string.** Every line the corner draws
/// carries its own place, and `plate_round` measures the plate off those, so
/// an inset row is inside its own plate without anything being told twice.
pub const SAYS_INSET: f32 = 14.0;

pub fn says_at(n: usize, size: f32) -> Vec2 {
    SAYS_AT + Vec2::Y * says_line(size) * n as f32
}

/// How thick the line round a plate is, and what colour it is.
///
/// A border and not only a shade. Jake asked for both: a shade alone over a
/// busy room still leaves the text sitting in the middle of whatever is behind
/// it, and the line is what says the words are a thing in front rather than a
/// thing in the room.
pub const PLATE_EDGE: f32 = 1.5;
pub const PLATE_LINE: Vec4 = vec4(1.0, 1.0, 1.0, 0.22);

/// A plate under a block of text: where its middle is, how big the shade is,
/// and how big the line round it is.
///
/// A middle and not a corner, because a `Quad`'s position is its middle. Given
/// a corner it draws the plate half its own width to the left of the words,
/// which is what it did: the first one of these was a corner and the shade sat
/// beside the text rather than under it.
pub struct Plate {
    pub at: Vec2,
    pub size: Vec2,
    pub line_size: Vec2,
}

/// The plate round a block of text, measured off the words.
///
/// Takes the lines as they are about to be drawn, each with where it goes and
/// how big it is, because the two blocks of text in this room are laid out
/// differently and neither of them should be laid out twice.
///
/// One plate for the block and not one a line. A line of this font is taller
/// than the gap between lines, so plates a line, each padded, lap over one
/// another, and two see-through quads in the same place are twice as dark as
/// one: the overlap shows as a band through the middle of the words.
pub fn plate_round(lines: &[(Vec2, &str, f32, Face)], centred: bool) -> Option<Plate> {
    let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));

    // **Measured in the face each line is drawn in.** Arcade spec 0110. The
    // two faces are not the same width at a size, so a plate measured in one
    // and filled with the other is the wrong shape, which is the fault
    // `said`'s own note is about with the wrapping instead of the face.
    for (at, words, size, face) in lines.iter() {
        let room = blitzkit::text::room_for_in(words, *size, *face);
        let from = if centred {
            vec2(at.x - room.x * 0.5, at.y)
        } else {
            *at
        };

        low = low.min(from);
        high = high.max(from + room);
    }

    if low.x > high.x {
        return None;
    }

    let size = high - low + Vec2::splat(PLATE_PAD * 2.0);

    Some(Plate {
        at: (low + high) * 0.5,
        size,
        line_size: size + Vec2::splat(PLATE_EDGE * 2.0),
    })
}
/// The gallery's lamps, per spec 0022.
///
/// Warm and close in, like a thing hung over an exhibit rather than a room
/// light. The shapes are pale and the walls behind them are not, so this is
/// about what falls on the row rather than about filling the room.
/// The back room, per spec 0024. One bulb in a tin shade, and the three
/// surfaces it lights.
///
/// **Colder and plainer than anywhere else in the building.** The hall is
/// warm wood and neon, the gallery is a lit room for looking at things, and
/// this is the room that was left over: bare block, a concrete floor, a
/// ceiling nobody finished. The lamp is a working bulb rather than a fitting
/// chosen to go with anything, so it is whiter than the gallery's and does
/// not reach as far.
pub const BACK_WALL: Vec4 = vec4(0.42, 0.41, 0.39, 1.0);
pub const BACK_FLOOR: Vec4 = vec4(0.30, 0.30, 0.31, 1.0);
pub const BACK_CEILING: Vec4 = vec4(0.17, 0.17, 0.18, 1.0);

/// What the hotel's guests are: a coat, trousers and a head, four ways.
///
/// **Three colours each, which is what says dressed.** They were one colour
/// from crown to toe, and a single material in the shape of a person is a
/// mannequin by definition: the only thing that tells a figure in a dark
/// corridor it is wearing something is where the colour stops.
///
/// Dark, because they are in a hallway lit by sconces at 1.85 and a colour
/// here is a multiplier rather than a paint. Four of them so a corridor is
/// not one person repeated, and no two share a head.
/// **Seven, and picked apart from the trousers.** Four coats, four
/// trousers and four skins all came off `shade % 4`, so the building
/// held four people and the fifth wore the first one's whole kit.
/// `people::worn` picks each off its own hash now, and seven against
/// six against eight does not come round.
///
/// **And spread by lightness, not only by hue.** The four sat between
/// 0.125 and 0.235, which is a tenth of a stop apart: under one lamp
/// they all came out the same tan and the crowd read as a uniform.
/// Three more take the range from 0.085 to 0.35, so there is a pale
/// coat and a near black one in a street and the eye has something to
/// tell them apart by at forty metres, where hue is gone and lightness
/// is not. Undyed wool, walnut, and cloth dyed until it stopped taking
/// any more.
pub const COATS: [Vec4; 7] = [
    vec4(0.16, 0.17, 0.235, 1.0),
    vec4(0.235, 0.145, 0.13, 1.0),
    vec4(0.125, 0.185, 0.175, 1.0),
    vec4(0.2, 0.185, 0.125, 1.0),
    vec4(0.350, 0.332, 0.295, 1.0),
    vec4(0.085, 0.082, 0.095, 1.0),
    vec4(0.175, 0.142, 0.105, 1.0),
];

/// What shows in the V the coat opens into. Spec 0387.
///
/// **Its own list, because a shirt is not a coat.** The garment under
/// one is linen or undyed wool rather than cloth dyed until it stopped
/// taking any more, which is what [`COATS`] is: the point of the
/// opening is that two cloths show at once, and a second draw from the
/// coats would have put the same seven there.
///
/// **Both lighter and darker than the coats.** Every shirt pale would
/// leave the palest coat, at 0.333, with nothing `people::APART` from
/// it: a V is a small piece of cloth and one that matches the coat
/// round it is an opening nobody can see. A soot-dark one is what a
/// pale coat gets, and the four lighter ones are what the rest get.
/// `people::tests::every_coat_has_a_shirt_to_stand_against` is what
/// holds that.
pub const SHIRTS: [Vec4; 5] = [
    vec4(0.600, 0.600, 0.555, 1.0),
    vec4(0.460, 0.430, 0.360, 1.0),
    vec4(0.330, 0.390, 0.470, 1.0),
    vec4(0.370, 0.220, 0.190, 1.0),
    vec4(0.085, 0.095, 0.100, 1.0),
];

/// **Spread past both ends of the coats, not tucked inside them.**
/// These ran 0.098 to 0.217 in lightness while the coats run 0.084 to
/// 0.333, so every pair of trousers sat inside the coats' own range
/// and the waist was the one place on a body with no line across it.
/// Jake, 2026-12-27: *the trousers are close enough to some coats
/// that the whole body below the neck is one dark column.* The note
/// here used to say darker than the coats, which four of the six
/// were not.
///
/// **And the step has to beat the coat's own shading, not just the
/// coat.** One coat measured 59 at the shoulder and 35 at the hem out
/// of 255, so a pair of trousers landing anywhere between those is
/// read as more of the same garment. Pairing them apart by half a
/// stop moved a villager's legs from 47 to 54 and changed nothing you
/// could see. Three dirty ones well under every coat, one mid, and
/// two of undyed wool well over, so [`people::worn_apart`] always has
/// a side with room in it.
pub const TROUSERS: [Vec4; 6] = [
    vec4(0.036, 0.04, 0.058, 1.0),
    vec4(0.052, 0.05, 0.062, 1.0),
    vec4(0.058, 0.068, 0.082, 1.0),
    vec4(0.128, 0.112, 0.098, 1.0),
    vec4(0.225, 0.195, 0.155, 1.0),
    vec4(0.285, 0.255, 0.205, 1.0),
];

/// What the ones at the top of the bridge wear over their shoulders.
/// Dyed wool: the colours a person could actually get out of a plant,
/// which is most of why old cloth looks the way it does.
pub const CLOAKS: [Vec4; 4] = [
    vec4(0.21, 0.085, 0.075, 1.0),
    vec4(0.10, 0.125, 0.185, 1.0),
    vec4(0.185, 0.155, 0.075, 1.0),
    vec4(0.095, 0.145, 0.105, 1.0),
];

/// And on their heads: iron, which out of doors at dusk is barely
/// lighter than the cloak and is meant to be. A bright helm is a
/// costume.
pub const HELM: Vec4 = vec4(0.165, 0.172, 0.185, 1.0);

/// The horn at Heimdall's side, which is horn: not white, not brass,
/// and darker at the bell where an ox's would be.
pub const HORN: Vec4 = vec4(0.30, 0.255, 0.185, 1.0);

/// The verge down either side of the rainbow's road.
///
/// **Pale, and that is a change of mind.** This said darker than the
/// deck and not part of it, on the argument that a kerb which lit
/// itself would read as two more bands of the rainbow. The argument is
/// still right about hue and was wrong about lightness. Lit like
/// everything else out there, 0.17 at dusk is black, and Jake, standing
/// beside the foot on 2026-12-15: *they're black*. A dark line either
/// side of a glowing one does say where the road stops, and it also
/// says the rail is a hole in the world.
///
/// So the rail keeps one flat colour a span, which is what stops it
/// being a band of anything, and is light enough to be masonry at
/// dusk. Over one is `bridge::KERB_GLOWS`, where it belongs: a span's
/// colour is a texel and a texel cannot hold more than one, so this is
/// the pale the picture carries and the glow is applied to the picture
/// as a whole.
pub const KERB: Vec4 = vec4(0.60, 0.62, 0.70, 1.0);

/// Hair, and the brows and whiskers that take their colour from it.
///
/// **Six.** This was the first list here not shared out of a list of
/// four, which was the fault: the coat, the trousers, the skin and the
/// brows all came off `shade % 4`. They each have their own hash now,
/// see `people::worn`, and `BROWS` is gone, because a brow is hair.
/// Jake, 2026-12-21: *very little variety between each of them.*
///
/// Dark. Hair at this light is nearly black whatever colour it is, and a
/// head of 0.5 grey beside a face of 0.34 is a wig.
pub const HAIRS: [Vec4; 6] = [
    vec4(0.050, 0.042, 0.040, 1.0),
    vec4(0.098, 0.066, 0.044, 1.0),
    vec4(0.165, 0.115, 0.072, 1.0),
    vec4(0.285, 0.225, 0.135, 1.0),
    vec4(0.215, 0.105, 0.055, 1.0),
    vec4(0.310, 0.300, 0.290, 1.0),
];

/// The mouth, which is a line across the lower face and not a hole in it.
///
/// **Darker than the darkest of the four skins, and warmer.** A lip on a
/// face is barely darker than the face, which at this light would be no
/// lip at all; `EYE` the other way is near black and reads as a slot. In
/// between, and off toward red.
pub const MOUTH: Vec4 = vec4(0.160, 0.090, 0.084, 1.0);

/// Skin, which is eight because four was the number that made a crowd
/// read as one person over and over.
///
/// **Spread rather than shaded.** The four were four steps down one
/// line, so a crowd of them read as the same person under four lamps.
/// These run from 0.17 to 0.47 and the undertone moves across them as
/// well as the lightness. The darkest was 0.145 for an evening and went
/// to pure silhouette in the mirror corridor: the nose and the mouth
/// were drawn and could not be seen, which is geometry paid for and
/// thrown away.
pub const HEADS: [Vec4; 8] = [
    vec4(0.34, 0.25, 0.185, 1.0),
    vec4(0.2, 0.145, 0.105, 1.0),
    vec4(0.41, 0.315, 0.25, 1.0),
    vec4(0.27, 0.185, 0.13, 1.0),
    vec4(0.47, 0.375, 0.305, 1.0),
    vec4(0.170, 0.118, 0.085, 1.0),
    vec4(0.325, 0.220, 0.150, 1.0),
    vec4(0.385, 0.300, 0.245, 1.0),
];

/// What the glazing of the lantern on the imaginarium's roof burns at, per
/// spec 0057. The one light this building shows a field a hundred and
/// thirty metres off.
///
/// **Warm, where the room under it is white.** The imaginarium's own six
/// lamps are `Vec3::ONE`, because the one room with nothing above it should
/// read as the pale one. This is not that light: `aloft::lantern` is boxed
/// in behind, so nothing of the room gets out through it. It is a lamp
/// standing on a roof, and against pale lime at that range a white lamp is
/// pale lime.
///
/// **Far past one, and biased hard warm, because the lamp in the shaft
/// cannot light it.** Colour here multiplies the lit result, so a panel
/// with nothing shining on it goes out when the world does, which is
/// backwards for a lamp. `Room::lantern_lamp` hangs inside the box and
/// these are its outside faces, pointing away: no lambert, no light. So
/// the warmth has to survive the clamp instead, and biased this hard it
/// does. Shot from `bridge::top` it is amber at night, apricot at dusk and
/// pale yellow at noon, and never white.
///
/// **It reads from the bridge and not from the roof.** Ten metres off it
/// is a flat tan band with nothing coming off it, because what makes a
/// lamp read up close is what it lands on, and the only thing the shaft's
/// lamp lands on out there is a pencil of roof at the kerb's foot. The
/// view this is for is the one at a hundred and thirty metres.
///
/// **It was the imaginarium's and is the building's.** Spec 0063 parked
/// that room and stood the lantern on the hall's roof instead, which is
/// the same roof it was standing on and the same view it is for.
pub const LANTERN: Vec4 = vec4(6.0, 2.8, 1.0, 1.0);

/// How much the gallery's panel lights itself, per spec 0039. Well short of
/// the neon's 3.2: a window with something in it, not a sign.
pub const MANDEL_LIT: Vec4 = vec4(1.7, 1.7, 1.8, 1.0);

/// And the frame round it, which the picture grows behind. Dark, so the
/// opening reads as an opening and not as the edge of a poster.
pub const MANDEL_FRAME: Vec4 = vec4(0.18, 0.16, 0.15, 1.0);

pub const BACK_SHADE: Vec4 = vec4(0.22, 0.21, 0.20, 1.0);
pub const BACK_BULB: Vec4 = vec4(3.1, 2.9, 2.5, 1.0);
/// The rig on the bench: the cubes under test, the jig holding them, and the
/// board the gauges are on.
///
/// The cubes are the one bright thing in the room, because they are the thing
/// the room is for and because a grey cube in a grey room is the placeholder
/// this building keeps being told off for.
/// **White, like the example's.** They were brass, which is a colour, and
/// the thing this is copying is not a colour: the engine's `load` example is
/// white cubes in a black window, and what makes it read is the edge between
/// the two. A little cool rather than flat white, so a face turned away from
/// the bulb is blue grey instead of grey.
pub const BACK_CUBE: Vec4 = vec4(0.88, 0.90, 0.94, 1.0);
/// And the lining of the bay they stand in, which is as near black as this
/// building draws.
///
/// It was a card the size of a tea tray behind the block. Spec 0025 lines
/// the whole far end of the room in it instead, because what the example
/// this room is copying has behind its cubes is not a dark rectangle, it is
/// nothing at all.
pub const BACK_LINING: Vec4 = vec4(0.025, 0.025, 0.03, 1.0);
pub const BACK_JIG: Vec4 = vec4(0.26, 0.26, 0.28, 1.0);
pub const BACK_GAUGE: Vec4 = vec4(0.10, 0.11, 0.12, 1.0);
/// The track a bar runs in, and the three bars: what the frame costs, what
/// its worst frame cost, and how many draws went into it.
///
/// Over one, so a bar burns rather than taking the room's light. A gauge
/// that goes dim when somebody stands in front of the bulb is a gauge you
/// read by moving your head.
pub const BACK_TRACK: Vec4 = vec4(0.04, 0.045, 0.05, 1.0);
/// And the clutter: galvanised buckets, tins of paint somebody started,
/// crates, a reel, a ladder and a broom.
///
/// Each its own colour rather than one grey for the lot. A room full of one
/// colour is a room full of one thing, however many shapes are in it.
pub const CRATE: Vec4 = vec4(0.52, 0.40, 0.26, 1.0);
pub const LADDER: Vec4 = vec4(0.58, 0.46, 0.30, 1.0);
pub const BROOM: Vec4 = vec4(0.36, 0.28, 0.17, 1.0);
pub const BUCKET: Vec4 = vec4(0.52, 0.55, 0.58, 1.0);
pub const TIN: Vec4 = vec4(0.30, 0.46, 0.44, 1.0);
pub const JAR: Vec4 = vec4(0.62, 0.60, 0.42, 1.0);
pub const REEL: Vec4 = vec4(0.26, 0.26, 0.29, 1.0);

/// Which of those one piece of clutter is.
pub fn clutter_of(thing: crate::back::Thing) -> Vec4 {
    match thing {
        crate::back::Thing::Bucket => BUCKET,
        crate::back::Thing::Tin => TIN,
        crate::back::Thing::Jar => JAR,
        crate::back::Thing::Reel => REEL,
        crate::back::Thing::Crate => CRATE,
    }
}
pub const BACK_READING: [Vec4; 3] = [
    vec4(1.30, 2.10, 1.35, 1.0),
    vec4(2.30, 1.55, 0.60, 1.0),
    vec4(1.00, 1.45, 2.40, 1.0),
];

pub const BACK_LAMP: Vec3 = glam::vec3(1.0, 0.96, 0.88);
pub const BACK_LIT: f32 = 1.5;
/// Short enough that it has nothing left by the time it reaches the lining.
///
/// A bulb that reaches the black makes it grey, and grey is a rectangle
/// painted on a wall rather than a space you could step into. Spec 0025.
pub const BACK_RANGE: f32 = 3.8;

/// The bay's own lamp: whiter than the room's bulb, stronger, and with a
/// range that dies a stride past the lip.
pub const BACK_BAY_LAMP: Vec3 = glam::vec3(1.0, 0.99, 0.96);
pub const BACK_BAY_LIT: f32 = 4.0;
pub const BACK_BAY_RANGE: f32 = 2.4;

pub const GALLERY_LAMP: Vec3 = glam::vec3(1.0, 0.91, 0.78);
pub const GALLERY_LIT: f32 = 1.45;
pub const GALLERY_RANGE: f32 = 5.4;

/// The tesseract's eight rooms, as colour. Spec 0021.
///
/// **Four colours and not eight.** A cell's name is an axis and an end, and
/// those are shown by two different things on purpose: the colour says which
/// of the four directions, and where the stripe sits on the panel says which
/// end of it. Eight colours is four pairs that have to be told apart by
/// shade, across a room, by somebody who is also trying to hold a rotation in
/// their head. Four is as many as anybody reads at a glance.
///
/// It also makes the one rule of the shape visible. Two cells meet when their
/// axes differ, so from inside a red room every panel is a colour that is not
/// red, and the room you cannot reach is the other red one. Nobody has to be
/// told that.
///
/// W is the odd one and is coloured like it: the three a person has are a
/// warm red, a green and a blue, in that order, and the one nobody has is a
/// violet that is not on the way between any of them.
pub const TESSERACT_AXES: [Vec4; 4] = [
    vec4(0.78, 0.20, 0.17, 1.0),
    vec4(0.26, 0.66, 0.28, 1.0),
    vec4(0.20, 0.42, 0.86, 1.0),
    vec4(0.62, 0.26, 0.82, 1.0),
];

/// A panel's colour, which is the axis of the cell beyond it.
pub fn tesseract_panel(axis: usize) -> Vec4 {
    TESSERACT_AXES[axis.min(3)]
}

/// Where the frame readout sits and how big, per spec 0056.
///
/// Bottom left, under everything else that lives there, because it is a
/// thing you turn on to look at rather than a thing the room is saying. Small
/// and plain: it is numbers, and numbers want to be read rather than noticed.
pub const COST_IN: f32 = 22.0;
pub const COST_UP: f32 = 26.0;
pub const COST_STEP: f32 = 21.0;
pub const COST_SIZE: f32 = 15.0;

/// The plate a cell's name is written on, which has to read off the panel it
/// is on rather than off the wall. Pale, so it works on all four.
pub const TESSERACT_PLATE: Vec4 = vec4(0.88, 0.87, 0.82, 1.0);

/// And the lettering on it.
///
/// Bright, because `text::drawn` makes an opaque texture with a dark ground
/// and the letters picked out of it, so what this multiplies is the letters.
/// Dark lettering on it is a black slab: that is what the first build drew,
/// and it is what the nook's own sign would draw if `SIGN_LETTERS` were not
/// gold and over one.
pub const TESSERACT_WORD: Vec4 = vec4(1.22, 1.20, 1.12, 1.0);

/// The small one of a thing, stood on the wall of the room it is through.
///
/// Pale and over one, like the lettering and for the same reason. It is drawn
/// on a saturated panel, it has to read on all four of them, and the only
/// light in here is the room's own lamp overhead, which a thing standing
/// against a wall is turned away from.
pub const TESSERACT_SIGN: Vec4 = vec4(1.30, 1.28, 1.20, 1.0);

/// The dark box the panels hang in.
///
/// Darker than the arcade's own walls and than the floor out past the door,
/// because there is no light in here but the room's own and a shell that
/// takes any of it is a shell you look at.
pub const TESSERACT_SHELL: Vec4 = vec4(0.030, 0.029, 0.036, 1.0);

/// How strongly a room is tinted by the colour of the cell it is.
///
/// The air tells you where you are and the panels tell you where you can go,
/// which is the division this room runs on. Standing in the red cell is
/// standing in red light, and that is a thing you know without looking at
/// anything.
///
/// **A quarter and not nearly a half**, because the ambient multiplies the
/// surface it falls on rather than adding to it. At 0.42 of a hue and no
/// plain fill at all, the green floor of the first cell came out at
/// (73, 76, 89), which is a grey with a blue lean: a green multiplied by a
/// violet is a grey, and every panel in the room was being asked to survive
/// that.
pub const TESSERACT_AIR: f32 = 0.20;

/// And the plain fill under it, so a panel reads as its own colour.
pub const TESSERACT_LIT: f32 = 0.13;

/// The lamp the room carries, because it cannot borrow one.
///
/// How bright, and how far it reaches as a fraction of the cell. A closed
/// box has no sun in it, so this is the only thing in here that makes one
/// face differ from another.
///
/// How high it hangs used to be here too, as 0.82 of the cell, and is
/// `tesseract::LAMP_DROP` now. A lamp's height is where its fitting holds
/// it, and said in two places it is two accounts of one thing: this one had
/// no fitting at all for as long as it was written here.
pub const TESSERACT_LAMP: f32 = 1.5;
pub const TESSERACT_LAMP_REACH: f32 = 1.8;

/// The shade on the end of it, which has to burn rather than take the room's
/// light.
///
/// **Five and not one and a half, and the arithmetic says why.** The lamp
/// is at the shade's own underside, so that face has the light in its plane
/// and takes no direct share of it at all: what falls on it is the ambient,
/// which is `TESSERACT_LIT` plus a fifth of the cell's hue and comes to
/// about 0.19. At 1.45 the shade drew at 0.28, a grey patch darker than the
/// lit ceiling round it, which is the fault it was put there to fix. It
/// wants roughly the reciprocal of that ambient, and this is in family with
/// the other things in this building that give off more than they are given:
/// neon at 3.2 and spec 0017's door frame at 2.4.
///
/// It takes the cell's tint with it, since the ambient it multiplies is
/// mostly the air. A lamp in red air reading red is the same bargain the
/// rest of the room already made.
pub const TESSERACT_SHADE: Vec4 = vec4(5.2, 5.1, 4.6, 1.0);

/// And the stem and rose that hold it, which are hardware rather than light
/// and take the shell's own dark.
pub const TESSERACT_FITTING: Vec4 = vec4(0.22, 0.22, 0.26, 1.0);

pub const BEHIND_FLOOR: Vec4 = vec4(0.018, 0.018, 0.024, 1.0);
pub const BEHIND_WALL: Vec4 = vec4(0.022, 0.022, 0.030, 1.0);
pub const BEHIND_COLUMN: Vec4 = vec4(0.045, 0.045, 0.055, 1.0);

/// The tesseract's map: eight boxes, four columns and two rows. Spec 0021.
///
/// **The one thing that made the room playable.** It was built without one,
/// and three goes at explaining the room from inside it all failed, because
/// a cell is a closed box with no landmark and everything in it is stated
/// relative to the frame you happen to be standing in. The map is the only
/// thing in here that does not move when you do.
///
/// **Colour says one thing and one thing only, which is the axis.** The first
/// build had it saying two: the box was tinted its axis's hue and then a
/// second colour was laid over it for where you are, the way out and what to
/// find. Nothing then told you whether a colour meant a direction or a
/// status, and Jake read it as hard to understand what it means. The fill is
/// the axis now, the same four hues the walls use, and status is a ring round
/// the box, which a legend under the grid names.
/// Where the key sits: in from the right edge, and up from the bottom.
///
/// **Right and not left, since spec 0378.** The corner's plate grows down
/// the left as it is given more to say, and with the full list behind H
/// open it reaches the bottom of a window: Jake, inside the tesseract with
/// H up, *opening the full help interferes with the text in the lower left
/// pane.* Bottom right is where this building has put a map since spec
/// 0115, and the one that lives there is `minimap`, which `Arcade::the_map`
/// already gives up inside the tesseract. So the two cannot be on screen
/// together and the corner is free.
///
/// `CELLS_IN` is `minimap::IN`, written again rather than borrowed: what a
/// panel is inset from an edge and what another panel in another room is
/// inset from the same edge are two questions whose answers happen to
/// agree.
pub const CELLS_IN: f32 = 22.0;
pub const CELLS_UP: f32 = 96.0;

/// The key under the map: how big the words are, how big the swatch beside
/// them, how far apart the rows sit, and how much air is left round the lot.
///
/// **Bigger than the corner's own line, not smaller.** It was 13 against the
/// corner's 14 with tighter leading than that, which is backwards: the
/// corner is prose you read once and this is the thing you glance at between
/// crossings to work out what you are looking at. Jake's reading was that it
/// is hard to read and that this room above all needs its colour hints very
/// clear.
///
/// The swatch is a bar rather than a square, because what it stands for is a
/// bar on the shape in your hand.
pub const CELLS_LEGEND: f32 = 18.0;
pub const CELLS_LEGEND_STEP: f32 = 29.0;
pub const CELLS_LEGEND_ROWS: usize = 4;
pub const CELLS_SWATCH: Vec2 = vec2(26.0, 9.0);
pub const CELLS_LEGEND_GAP: f32 = 11.0;

/// How wide the key's plate is, worked out from the words on it.
///
/// Measured rather than written down. It was a constant, and a constant is a
/// second account of how long a line of text is: at 132 the count ran off the
/// end of its own plate and at 218 it still did with the words a size bigger.
pub fn cells_key_wide(lines: &[String]) -> f32 {
    let widest = lines
        .iter()
        .map(|line| blitzkit::text::room_for(line, CELLS_LEGEND).x)
        .fold(0.0f32, f32::max);

    CELLS_LEGEND_GAP + CELLS_SWATCH.x + CELLS_LEGEND_GAP + widest + CELLS_LEGEND_GAP
}

/// Its own plate, darker than the rest of the building's, because what is
/// behind it is a lit panel the size of a wall.
pub const CELLS_PLATE: Vec4 = vec4(0.0, 0.0, 0.0, 0.80);

/// The three colours the shape in your hand picks cells out in, and that the
/// key names. Named, because a colour nobody is told the meaning of is the
/// mistake this room has already made twice.
pub const CELLS_HERE: Vec4 = vec4(1.0, 1.0, 1.0, 0.95);
pub const CELLS_WAY: Vec4 = vec4(0.98, 0.84, 0.36, 0.95);
pub const CELLS_GOAL: Vec4 = vec4(0.36, 0.84, 1.0, 0.95);

/// And the fourth, which is every cell that has been stood in.
///
/// **The map claimed to fill in and did not.** `Found` has said since it was
/// written that the map fills in as it is walked rather than arriving
/// complete, and the only thing that ever filled in was the count under the
/// key. Eight rooms alike but for a word is the fault this room keeps
/// making, and a shape that remembers where you have been is the cheapest
/// answer to it that does not hand anybody a route.
///
/// Dim, and the weakest of the four, so the three the room is actually about
/// still win the bar they share. Bright enough to tell from `HELD_FRAME`,
/// which is what an unwalked cell stays.
pub const CELLS_WALKED: Vec4 = vec4(0.42, 0.44, 0.52, 0.95);

/// What the legend says about each, in the order it lists them.
pub const CELLS_LEGEND_SAYS: [&str; CELLS_LEGEND_ROWS] = [
    "where you are",
    "the way out",
    "what to find",
    "where you have been",
];

/// The map you carry, per spec 0021: the whole frame, and the cell you are
/// standing in picked out of it.
///
/// Dim enough that the eight cells read as one object rather than eight, and
/// the lit parts bright enough to find without looking for them. The frame
/// was 0.40 and the cell you are in did not stand out of it. The way out
/// and what to find take the same two colours the legend names, so the thing
/// in your hand and the words under it agree.
pub const HELD_FRAME: Vec4 = vec4(0.20, 0.20, 0.25, 1.0);

/// How much brighter a lit bar is than the swatch that names it.
///
/// Past one, so it burns with no light on it the way a cabinet's band does.
/// What it multiplies is the key's own colour rather than a second set of
/// numbers, so the bar in your hand and the swatch under it cannot drift
/// apart: there is one colour per meaning and the shape is the loud copy.
pub const HELD_GLOW: f32 = 2.1;

pub fn held_of(colour: Vec4) -> Vec4 {
    (colour.truncate() * HELD_GLOW).extend(1.0)
}

/// The same thing again on a face of the map, which goes the other way about.
///
/// A face of the held room burns at `HELD_GLOW`, so a pale object on it is
/// lost in it. Nearly black, and it reads as a silhouette cut in the square,
/// which at that size is all there is room for anyway.
pub const HELD_THING: Vec4 = vec4(0.10, 0.10, 0.12, 1.0);

/// The frame round the door at the far end, per spec 0017.
///
/// `behind::LAMP_COLOUR` at 2.4. Colour is an unclamped multiplier in this
/// engine, so past one a surface gives off more than it is given: the frame
/// is the one thing in that room you can see from across it, and it lights
/// nothing and casts no shadow for the privilege.
///
/// The lamps' own colour and not a warmer one. Everything in that room is the
/// same cold blue-white on the same regular grid, and whoever hung the lamps
/// put in the door.
///
/// **A light was hung in the opening first and it did nothing.** Not a matter
/// of intensity: at 0.85 over a range of 7.5 the floor two metres away stayed
/// black, and at 3.0 over 14 it stayed exactly as black. Instrumenting the
/// list showed that lamp surviving the cull and ranking first of the two that
/// reach the shader at that end of the room, so it was being carried and
/// giving nothing.
///
/// The reason is the palette. Every surface in that room is between 0.018 and
/// 0.045, and a hundredth of white is black on a screen whatever shines on
/// it. What lights the columns in there is the sun, which throws 83 metres
/// against a ceiling lamp's 9.5. So the door carries its own light in its
/// colour, which is the one thing that works in a room this dark.
pub const BEHIND_FRAME: Vec4 = vec4(1.728, 1.872, 2.208, 1.0);

/// The way out, lit from the dark side. Spec 0011.
///
/// Brighter than the door at the far end and bluer, so that from anywhere in
/// the room the two ways out of it are told apart at a glance: the far door
/// is a cool white rectangle and this is a blue one with something turning in
/// it. The sign over it is green and stays the only thing in here with a word
/// on it.
///
/// Past one on every channel, so it carries itself with no lamp. There is no
/// lamp to give it: the room is already pushing more at the engine than it
/// will take, which is why the frame at the far end does the same.
pub const BEHIND_PORTAL: Vec4 = vec4(1.1, 2.3, 4.6, 1.0);

pub const LEAF: Vec4 = vec4(0.17, 0.31, 0.19, 1.0);

/// What a broadleaf's crown comes out in the field.
///
/// **The field is the one place in this building with no colour of its
/// own.** Every room inside owns one and you know which you are in from
/// a single frame: the cellar is wood and firelight, the hall is
/// magenta, the baths are tile, the nook is books. Outside, the garden,
/// the approach and the field are one dusk grey-green from end to end.
/// This is the field's.
///
/// **Mostly alive, which is what it was not.** Jake, 2026-12-08, looking
/// at the pond: *the drab and depressing colors are there. trees should
/// look alive, most of them.* This was four colours with three of them
/// turned, so three broadleaves in four were painted a season, and the
/// fourth was a 0.46, 0.60, 0.21 olive dull enough to read as turned as
/// well. A stand of them came out mustard from end to end.
///
/// **Six, because one colour is a painted set.** That half of the old
/// note stands and is the reason this is a list at all. Jake's
/// photograph of City Creek is yellow, orange, rust and still-green in
/// one frame, and what makes it read as a season rather than as a filter
/// is that no two trees agree. The bare branches over them are a tree
/// with no crown now rather than a colour in here.
///
/// So: four greens, each a different green, and two turned ones bright
/// enough to be a tree in the sun rather than a tree in a fog.
///
/// **Which the tree's own seed cannot give out here.** `field::kinds` is
/// three prototypes with a seed apiece, so every oak in the field is the
/// same oak turned and scaled, and picking off that seed painted each
/// species one colour. What differs from tree to tree out there is where
/// it stands, so that is what this is picked off. In the garden, where
/// each tree is written down on its own, it is the seed.
///
/// **Against a grey picture rather than a green one**, which is what
/// `garden::broadleaf` draws. These are the whole colour of the leaf and
/// not a bias on one, so they are about twice what they would be as a
/// tint.
pub const LEAF_CROWN: [[Vec4; crate::garden::SHADES]; 8] = [
    // the greens, each a different green rather than one green at four
    // brightnesses, which `garden::shade_of` is already doing on top
    [
        vec4(0.30, 0.78, 0.26, 1.0),
        vec4(0.24, 0.62, 0.22, 1.0),
        vec4(0.40, 0.92, 0.30, 1.0),
        vec4(0.52, 0.86, 0.22, 1.0),
    ],
    [
        vec4(0.48, 1.05, 0.30, 1.0),
        vec4(0.38, 0.88, 0.26, 1.0),
        vec4(0.62, 1.18, 0.36, 1.0),
        vec4(0.70, 1.02, 0.26, 1.0),
    ],
    [
        vec4(0.30, 0.86, 0.44, 1.0),
        vec4(0.24, 0.70, 0.36, 1.0),
        vec4(0.38, 0.98, 0.52, 1.0),
        vec4(0.46, 0.90, 0.34, 1.0),
    ],
    [
        vec4(0.72, 1.10, 0.30, 1.0),
        vec4(0.60, 0.95, 0.26, 1.0),
        vec4(0.88, 1.22, 0.34, 1.0),
        vec4(0.95, 1.05, 0.24, 1.0),
    ],
    [
        vec4(0.26, 0.70, 0.30, 1.0),
        vec4(0.20, 0.56, 0.26, 1.0),
        vec4(0.34, 0.84, 0.36, 1.0),
        vec4(0.44, 0.78, 0.24, 1.0),
    ],
    // and the turned ones, well past one because a dark orange is a brown
    [
        vec4(2.90, 2.05, 0.26, 1.0),
        vec4(2.45, 1.62, 0.18, 1.0),
        vec4(3.20, 2.35, 0.34, 1.0),
        vec4(2.60, 1.85, 0.46, 1.0),
    ],
    [
        vec4(2.80, 0.95, 0.16, 1.0),
        vec4(2.35, 0.70, 0.13, 1.0),
        vec4(3.10, 1.30, 0.22, 1.0),
        vec4(2.55, 1.55, 0.18, 1.0),
    ],
    [
        vec4(2.60, 0.30, 0.14, 1.0),
        vec4(2.15, 0.22, 0.11, 1.0),
        vec4(3.00, 0.52, 0.18, 1.0),
        vec4(2.40, 0.70, 0.16, 1.0),
    ],
];

/// And what a patch of fallen leaves comes out.
///
/// **Its own list, since the crowns stopped being turned.** This was
/// `LEAF_TURNED` without its last entry, which was right while a crown
/// and the litter under it were the same colours: a leaf on the ground
/// is one that came off the tree above it. Now that most crowns are
/// green, the two have stopped agreeing, and two uses of one list that
/// have stopped agreeing are two lists.
///
/// Turned, all three, because a leaf on the ground is one that is done.
/// Brighter than they look, for the same reason the turned crowns are:
/// these multiply a lit result, and a patch of litter lies flat on the
/// ground where that result is low.
pub const LEAF_FALLEN: [Vec4; 3] = [
    vec4(2.20, 1.45, 0.22, 1.0),
    vec4(2.05, 0.58, 0.16, 1.0),
    vec4(2.35, 0.92, 0.19, 1.0),
];

pub fn litter_of(which: u32) -> Vec4 {
    LEAF_FALLEN[which as usize % LEAF_FALLEN.len()]
}

/// What one tree's leaves come out: not a colour, a set of them.
///
/// **A crown is not one colour.** Jake, 2026-12-08: *a more convincing
/// look would have the leaves themselves vary in color [...] it reads as
/// ideas of color but lands as mud.* A tree used to take one entry and
/// draw its whole crown in it, with `garden::shade_of` the only thing
/// that differed between its four meshes, which is one colour at four
/// brightnesses and reads as a painted shape. These are four colours that
/// belong to one tree, and the shade still rides on top of them.
///
/// **One a shade bucket, because that is how a crown is already cut.**
/// Spec 0138 bakes a crown into `garden::SHADES` meshes by the shade each
/// sprig carries, and those sprigs are scattered through the crown rather
/// than stacked, so a colour a bucket is a colour scattered through the
/// leaves. It costs no mesh and no draw.
///
/// The shade a bucket stands for is dimmer at the bottom of the range, so
/// these differ in hue and hold roughly one brightness. Written the other
/// way the darkest leaves would be dark twice.
///
/// **The conifers do not turn**, which is the other half of the
/// photograph: the evergreens stay where they are and the broadleaves go
/// round them. They keep `LEAF` biased by the species tint, the same
/// colour in every bucket, so only the shade tells their meshes apart.
///
/// A species tint is a bias on a green and means nothing to a leaf whose
/// colour is written whole, so a broadleaf takes its set from the list
/// and what tells two species apart out here is the cutout and the bark.
pub fn leaves_of(kind: crate::garden::Kind, which: u32) -> [Vec4; crate::garden::SHADES] {
    let tint = kind.tint();

    match kind {
        // **Its own four and not one of the eight**, because the eight
        // are what a wood is painted from and this is one tree. Picking
        // it out of the list by a seed would hand it to whichever tree
        // happened to land on that index the next time a colour was
        // added.
        crate::garden::Kind::Glasir => GLASIR_CROWN,
        _ if kind.leaf() == crate::garden::Leaf::Broad => {
            LEAF_CROWN[which as usize % LEAF_CROWN.len()]
        }
        _ => [LEAF * vec4(tint.x, tint.y, tint.z, 1.0); crate::garden::SHADES],
    }
}

/// What Glasir's leaves are, which is Jake's painting read off the board.
///
/// Gold with red through it, and the red scattered rather than laid on:
/// spec 0138 cuts a crown into one mesh a shade bucket, and the sprigs of
/// a bucket are spread through the whole crown, so a red bucket is red
/// flecks in a gold tree. That is what the painting does with a knife.
///
/// **Well past one, like the turned broadleaves.** These multiply a lit
/// result, and the thing stands at night in front of black sky. The
/// shaded bucket is the crown's underside, which in the painting is
/// nearly olive.
/// The light Glasir throws on the yard, and what colour it is.
///
/// Gold and warm, under the hearth's own reach: the fire is a fire and
/// this is a tree that glows, so it lights further and less hard.
pub const GLASIR_SHADE: glam::Vec3 = glam::vec3(1.0, 0.76, 0.34);
pub const GLASIR_THROWS: f32 = 2.4;

pub const GLASIR_CROWN: [Vec4; crate::garden::SHADES] = [
    vec4(7.00, 5.30, 0.70, 1.0),
    vec4(3.60, 2.40, 0.40, 1.0),
    vec4(8.20, 6.60, 1.30, 1.0),
    vec4(6.60, 1.75, 0.30, 1.0),
];

/// The one colour a crown comes to when it is too far off to have four.
///
/// **The mean and not a pick**, for the reason `garden::far_shade` is the
/// mean of the shades: what a clump of all four comes to is their
/// average, and picking one of them draws a wood in a colour only a
/// quarter of it is.
pub fn leaves_lumped(leaves: [Vec4; crate::garden::SHADES]) -> Vec4 {
    leaves.iter().sum::<Vec4>() / crate::garden::SHADES as f32
}

/// A leaf colour at one of `garden::SHADES` brightnesses.
///
/// **The alpha is not part of the shade.** `LEAF_CROWN` and [`LEAF`] are
/// written with an alpha of one, which is what puts a crown in the solid
/// run, where it writes its depth in spec 0047's cut-out prepass and so
/// hides what is behind it. Multiplied as a whole `Vec4` the shade took
/// the alpha down with the colour: `garden::shade_of` runs 0.835 to 1.045,
/// so three of a tree's four buckets came out see-through, wrote no depth
/// at all, and were drawn in the translucent run among the clouds.
///
/// What that reads as is the fault Jake found on 2026-12-15, looking up
/// from the foot of the bridge: *the clouds look like they're in front of
/// everything, even the tree*. The glory round Valhalla is a shell, which
/// spec 0099 draws after every other see-through thing, so a cloud eleven
/// hundred metres off painted itself over a crown fifteen metres from his
/// eye. The cloud was drawn where it was told to be. What was wrong was
/// that the tree had stopped being solid.
pub fn shaded(leaf: Vec4, by: f32) -> Vec4 {
    (leaf.truncate() * by).extend(leaf.w)
}

/// The field, per spec 0040: the ground, a tuft of grass standing in it, and
/// the four flowers.
///
/// **The ground is lighter than a tuft and the tuft is lighter than a
/// leaf.** Grass seen flat from above is the sky's colour mixed into it
/// and a blade seen side on is not, so a field painted in one green is a
/// billiard table. Three steps, each darker than the last, and that
/// ordering is the argument rather than the particular greens.
///
/// **Which is why they could turn and the rule still holds.** Late in
/// the year grass is tawny rather than green, with the green left in the
/// blade and gone from the sward. The two here went over by the same
/// amount, so the step between them is what it was.
///
/// **And this is now the whole of the ground's colour**, per spec 0194. It
/// was 0.47, 0.455, 0.235, a khaki, and it was drawn multiplied by
/// `field::turf`, which was itself written in two greens, so what reached
/// the screen was one grass times another: 0.057, 0.078, 0.013, with blue
/// at a sixth of green where each of the two had it at a half. The picture
/// is a grain now and carries no colour, so this is what the ground
/// reflects: 0.107, 0.144, 0.057 after the grain's own 0.463, which is a
/// third again the light the old pair gave back and four times the blue.
pub const FIELD_GROUND: Vec4 = vec4(0.23, 0.31, 0.124, 1.0);
pub const FIELD_TUFT: Vec4 = vec4(0.40, 0.375, 0.180, 1.0);

/// The pond out in the field, per spec 0129: its water, the silt under it,
/// the stone that holds it and the soil its islands carry.
///
/// **Its own colours and not the garden's.** The koi pond is a pond you look
/// into, lit by a sky over a walled garden and dark so that a fish reads
/// against it. This one is a pond you look across, and most of what you see
/// of it is whatever is above it: the two happen to agree about being grey
/// and would stop agreeing the moment either was tuned for what it is for.
///
/// See-through, but less than the garden's. A metre of open water over silt
/// is not glass, and what is under this one is worth nothing to look at.
pub const FIELD_WATER: Vec4 = vec4(0.105, 0.125, 0.135, 0.86);
pub const FIELD_SILT: Vec4 = vec4(0.085, 0.075, 0.060, 1.0);

/// What the water gives back, and the water's own colour laid over it.
///
/// **Two draws, because the glass takes no light.** Engine spec 0092
/// multiplies this tint through a picture that was lit when it was drawn,
/// so the reflection comes back whole and flat, with none of the chop and
/// none of the water's own darkness in it. The sheet over it carries both,
/// thin enough to see the reflection through and dark enough that the pond
/// is water rather than a mirror lying in a field.
///
/// A reflection in water is never as bright as what it reflects: a little
/// under one, and tilted toward the green the water already is.
pub const FIELD_GIVES_BACK: Vec4 = vec4(0.72, 0.78, 0.78, 1.0);
pub const FIELD_OVER_GLASS: Vec4 = vec4(0.105, 0.125, 0.135, 0.42);

/// The bank the water rises through, which is wet ground with cobbles set
/// in it, and the soil an island holds.
///
/// Darker and browner than the grass above it: what is under the stones at
/// a pond's edge has been wet all year.
pub const FIELD_BANK: Vec4 = vec4(0.225, 0.205, 0.165, 1.0);

/// And the stones set in the face of it, which are river cobbles and not
/// the quarried edge of the garden's pond.
///
/// Warmer and darker than the band they are set in, because what reads as a
/// stone set in mortar is the mortar being the paler of the two.
pub const FIELD_SET: Vec4 = vec4(0.255, 0.245, 0.228, 1.0);
pub const FIELD_ISLE: Vec4 = vec4(0.165, 0.125, 0.082, 1.0);

/// A duck: the drake's head, the grey he carries behind it, the hen's whole
/// brown self, and the two bills.
///
/// **What tells a mallard from a shape on the water is the head.** At the
/// far side of a pond a duck is forty centimetres of silhouette, and the one
/// thing that reads at that size is a dark head over a pale body.
///
/// Two colours a bird and not three. A drake's breast is a chestnut band
/// between the two, and the body is one mesh in one colour: a third colour
/// would have to be a texture or a second mesh, for a band that is four
/// pixels across the water.
pub const DUCK_HEAD: Vec4 = vec4(0.075, 0.165, 0.105, 1.0);
pub const DUCK_BACK: Vec4 = vec4(0.545, 0.535, 0.505, 1.0);
pub const DUCK_HEN: Vec4 = vec4(0.385, 0.305, 0.215, 1.0);
pub const DUCK_BILL: Vec4 = vec4(0.72, 0.625, 0.235, 1.0);
pub const DUCK_HEN_BILL: Vec4 = vec4(0.285, 0.245, 0.185, 1.0);

/// And the flowers, as inks rather than lights: a flower is a picture of
/// stalks with a head on each, so what says which flower it is is what the
/// picture is painted with. They were a light on a box and the box was the
/// fault, per spec 0040.
pub const FIELD_HEADS: [[u8; 3]; 4] = [
    [228, 206, 92],
    [214, 112, 140],
    [238, 234, 226],
    [146, 124, 206],
];

/// What burns in a stone lantern: a candle behind paper, which is warm against
/// everything else out here being the colour of rain.
pub const LANTERN_LIT: Vec3 = vec3(1.0, 0.82, 0.52);

/// The lamp a cabinet's band throws into the room: how far it reaches, how
/// bright it burns, and how much brighter the one you are standing at is.
///
/// A band on its own is a bright rectangle and nothing else. The engine has no
/// bloom, so what makes a tube read as a tube is not the tube, it is the
/// colour it puts on the wall behind it and the floor under it. Thirteen
/// glowing bars that lit nothing were thirteen coloured bars, which is what
/// Jake called them.
///
/// Calibrated against lantern's candle, which is 0.5 over a range of 9.
pub const LAMP_RANGE: f32 = 3.0;
pub const LAMP_INTENSITY: f32 = 0.5;
pub const LAMP_LIT: f32 = 2.2;

/// The neon on a cabinet: how bright the band burns, how thick it is, and
/// where up the front it sits.
///
/// Colour here is an unclamped multiplier, so anything past 1 glows with no
/// light on it. securitysweep's tripwires are 7.0 and its finish line 5.6,
/// which is where this number comes from.
///
/// It is the one thing in the room that is lit from the doorway. Spec 0003
/// keeps a screen dark until you are within reach of it, and that is about
/// what the room is offering you rather than about what it looks like. A real
/// cabinet's trim is on whether or not anyone is standing at it.
pub const NEON: f32 = 3.2;
pub const NEON_THICK: f32 = 0.055;
pub const NEON_UP: f32 = 0.93;

/// The marquee: how tall the name is drawn in texels, how tall the band is in
/// the world, and how much of the cabinet's front it spans.
///
/// A lit bar with nothing on it is a lit bar, which is what Jake called it.
/// Every cabinet ever built has the game's name across the top, and that is
/// most of what tells you to walk up to one. Spec 0037 of the engine is what
/// lets a word go on a thing in the world rather than on the glass.
pub const SIGN_TEXELS: f32 = 48.0;
pub const SIGN_TALL: f32 = 0.17;
pub const SIGN_SPAN: f32 = 0.86;

/// How much of its grey a tint loses before it is burnt into a band.
///
/// A tint straight off a picture is pale, something like (0.5, 1.0, 0.75), and
/// multiplying that by anything bright puts every channel past 1 and the
/// screen clamps all three to white. Thirteen white tubes is what the first
/// build of this gave.
///
/// So the grey comes out first: each channel is remapped from its own weakest
/// up to its brightest, which leaves the weakest at nothing and the brightest
/// at full, and only then is it burnt. Neon is a saturated colour in life as
/// well.
pub const NEON_FLOOR: f32 = 0.2;

/// A cabinet's band, in its own game's colour.
pub fn neon_of(glow: Vec3) -> Vec4 {
    let dullest = glow.min_element();
    let range = (1.0 - dullest).max(NEON_FLOOR);
    let saturated = ((glow - Vec3::splat(dullest)) / range).clamp(Vec3::ZERO, Vec3::ONE);

    // a picture with no colour in it gets a white tube rather than a black one
    let colour = if saturated.max_element() < 0.15 {
        Vec3::ONE
    } else {
        saturated
    };

    (colour * NEON).extend(1.0)
}

/// What colour a screenshot lends the room.
///
/// The smallest level of its own mip chain is the picture averaged down to
/// almost nothing, which is the average colour and costs nothing to read.
/// Normalised to its brightest channel, so this is a tint and `LAMP_INTENSITY`
/// alone says how bright the lamp is. A picture with no colour in it at all
/// lends white rather than nothing.
pub fn glow_of(art: &blitzkit::texture::TextureData) -> Vec3 {
    let Some(level) = art.levels.last() else {
        return Vec3::ONE;
    };

    let mut sum = Vec3::ZERO;
    let mut seen = 0.0;
    for texel in level.pixels.as_chunks::<4>().0 {
        sum += glam::vec3(texel[0] as f32, texel[1] as f32, texel[2] as f32);
        seen += 1.0;
    }
    if seen == 0.0 {
        return Vec3::ONE;
    }

    let mean = sum / (seen * 255.0);
    let brightest = mean.max_element();
    if brightest < 1e-3 {
        Vec3::ONE
    } else {
        mean / brightest
    }
}

/// How bright this cabinet is, given whether it can be played and whether the
/// sight is on it.
///
/// One that will not run is never lit, however long you point at it. Spec 0001
/// already refuses to start it, and a cabinet that lights up and then does
/// nothing is worse than one that never lit.
pub fn look_of(built: bool, lit: bool) -> Look {
    if !built {
        return Look {
            body: BODY_UNBUILT,
            screen: Vec4::splat(DIMMED).with_w(1.0),
        };
    }

    if lit {
        Look {
            body: BODY_LIT,
            screen: Vec4::ONE,
        }
    } else {
        Look {
            body: BODY,
            screen: Vec4::splat(DIMMED).with_w(1.0),
        }
    }
}

/// How bright one of the far wall's shapes is.
///
/// A smaller step than a cabinet's, and that is the whole point. Brightening
/// is this room's way of saying press enter, and a shape has nothing to press:
/// it lit up exactly as a cabinet does and then did nothing, which is the same
/// promise an unbuilt cabinet is kept dark to avoid making.
///
/// Not none, though. Five of them stand 0.72 apart and the name under the
/// sight belongs to one of them. Enough to say which, not enough to say press.
pub fn shape_colour(lit: bool, see_through: bool) -> Vec4 {
    let colour = if lit {
        vec4(0.58, 0.56, 0.66, 1.0)
    } else {
        vec4(0.44, 0.42, 0.52, 1.0)
    };

    if see_through {
        colour.with_w(SHAPE_SEE_THROUGH)
    } else {
        colour
    }
}

/// How much of a see-through shape you can see through, per spec 0092.
///
/// Further over than the sauna's glass at 0.26, because what is worth
/// seeing here is the shape's own far side rather than the room behind it,
/// and at a quarter the near face of a teapot was a smear with the handle
/// lost in it.
pub const SHAPE_SEE_THROUGH: f32 = 0.38;

#[cfg(test)]
mod tests {
    /// Spec 0199: no tree wears one colour, and a turned one is a colour
    /// rather than a mud.
    ///
    /// **Both halves, because either alone is met by what this replaced.**
    /// Four copies of one entry would pass a test that only asks whether a
    /// turned leaf is bright, and the old 1.05, 0.42, 0.12 would pass a
    /// test that only asks whether a tree's four differ: it was one colour
    /// a tree, and an orange by hue that reached the screen as a brown.
    ///
    /// A leaf that is still green is not asked to be bright. What the
    /// second half holds is that a tree whose red channel leads by half
    /// again is one that was meant to read as turned, and that it starts
    /// far enough above one to survive being dimmed.
    #[test]
    fn no_tree_wears_one_colour_and_no_turned_one_is_mud() {
        let mut turned = 0;

        for (n, tree) in super::LEAF_CROWN.iter().enumerate() {
            let first = tree[0];

            assert!(
                tree.iter().any(|leaf| *leaf != first),
                "tree {} wears {:?} in every one of its {} buckets",
                n,
                first,
                tree.len()
            );

            for leaf in tree {
                if leaf.x > leaf.y * 1.5 {
                    turned += 1;

                    assert!(
                        leaf.x > 2.0,
                        "tree {} carries a turned leaf at {:?}, whose red \
                         leads but not far enough above one to land as a \
                         colour once it is dimmed",
                        n,
                        leaf
                    );
                }
            }
        }

        assert!(
            turned >= super::LEAF_CROWN.len(),
            "only {} turned leaves across {} trees, so the field has no \
             autumn in it to get wrong",
            turned,
            super::LEAF_CROWN.len()
        );
    }

    /// Spec 0097: a fitting glows by the lamp it holds, and the dimmest one
    /// still glows.
    ///
    /// **Both halves, because either alone is met by something wrong.** One
    /// colour for every fitting is what this replaced, and it passes any
    /// test that only asks whether a shade is past one. A plain multiple of
    /// the lamp is commensurate and puts the mirrors' 0.35 under one in
    /// every channel, which in this engine is a fitting with no light in it.
    /// Every shade in the building, so a new one cannot be added without
    /// this list noticing it is not here.
    fn every_shade() -> [(&'static str, Vec3); 5] {
        [
            ("the table lamp", crate::cellar::SHADE),
            ("a wall sconce", crate::study::SHADE),
            ("a pendant", crate::study::PENDANT_SHADE),
            ("the sign's lamp", crate::sign::SHADE),
            ("a gallery lamp", crate::room::GALLERY_SHADE),
        ]
    }

    #[test]
    fn a_shades_glass_hangs_under_it_and_not_in_its_face() {
        for (what, size) in every_shade() {
            let at = glam::vec3(1.0, 2.0, 3.0);
            let (glass, big) = glass_of(at, size);

            let body_foot = at.y - size.y * 0.5;
            let lit_crown = glass.y + big.y * 0.5;
            let lit_foot = glass.y - big.y * 0.5;

            assert!(
                lit_crown > body_foot,
                "{}: its glass ends at {:.4} and the shade's underside is {:.4}, so the two are apart and the body shows between them",
                what,
                lit_crown,
                body_foot
            );
            assert!(
                lit_foot < body_foot,
                "{}: its glass stops at {:.4} inside a shade whose underside is {:.4}, so none of it is on show",
                what,
                lit_foot,
                body_foot
            );
        }
    }

    #[test]
    fn no_shades_glass_is_as_wide_as_the_shade() {
        for (what, size) in every_shade() {
            let (_, big) = glass_of(Vec3::ZERO, size);

            assert!(
                big.x < size.x && big.z < size.z,
                "{}: its glass is {:?} in a shade of {:?}, so its sides stand in the shade's own and fight",
                what,
                big,
                size
            );
            assert!(
                big.x > 0.0 && big.y > 0.0 && big.z > 0.0,
                "{}: its glass is {:?}, which draws nothing",
                what,
                big
            );
        }
    }

    #[test]
    fn every_lamp_in_the_building_is_drawn_as_a_shade() {
        let drawn = include_str!("main.rs");
        let lines: Vec<&str> = drawn.lines().collect();

        for (n, line) in lines.iter().enumerate() {
            if !line.contains("aim::fitting(") {
                continue;
            }

            let from = n.saturating_sub(6);
            let near = lines[from..n].iter().any(|l| l.contains("push_shade("));

            assert!(
                near,
                "the lamp on line {} is pushed without a shade over it, so it draws as a white card",
                n + 1
            );
        }
    }

    #[test]
    fn a_fitting_glows_by_the_lamp_it_holds() {
        let bright = fitting(GALLERY_LAMP, GALLERY_LIT);
        let dim = fitting(crate::mirrors::LAMP_COLOUR, crate::mirrors::LAMP_LIT);

        assert!(
            bright.x > dim.x,
            "the gallery's lamp is {:.2} against the mirrors' {:.2} and its fitting is not brighter",
            GALLERY_LIT,
            crate::mirrors::LAMP_LIT
        );

        // and the dimmest in the building is still glass and not a grey box
        for one in [
            fitting(crate::mirrors::LAMP_COLOUR, crate::mirrors::LAMP_LIT),
            fitting(crate::study::SCONCE_COLOUR, crate::study::PENDANT_LIT),
            fitting(crate::study::SCONCE_COLOUR, crate::study::SCONCE_LIT),
            fitting(crate::sign::LAMP_COLOUR, crate::sign::LAMP_LIT),
            fitting(crate::cellar::LAMP_COLOUR, crate::cellar::LAMP_LIT),
            bright,
        ] {
            assert!(
                one.x > 1.0,
                "a fitting at {:.2} in its brightest channel has no light of its own",
                one.x
            );
        }
    }
    use super::*;

    /// Spec 0020: the wear lifts the carpet's dark ground far enough to see
    /// and not so far as to read as a light on the floor, and quietens its
    /// bright threads on the way.
    ///
    /// **Counted in code values and not in linear light**, which is the whole
    /// reason this test is worth having. The hardware blends in linear light,
    /// so that is where the blend is worked out, but a ratio there says
    /// nothing about whether anybody can see it: the weave's ground is five
    /// thousandths of full once it is linear, and a wash that doubled it was
    /// four of 255 on the screen and invisible in the room. Two frames of the
    /// near bay differenced is where that number came from, and eighteen is
    /// what the setting here measured the same way.
    #[test]
    fn the_worn_track_can_be_seen_and_is_not_a_spotlight() {
        // out of the picture into light, and back again, which is the trip
        // every channel makes
        fn straight(srgb: f32) -> f32 {
            if srgb <= 0.040_45 {
                srgb / 12.92
            } else {
                ((srgb + 0.055) / 1.055).powf(2.4)
            }
        }
        fn shown(light: f32) -> f32 {
            255.0
                * if light <= 0.003_130_8 {
                    light * 12.92
                } else {
                    1.055 * light.powf(1.0 / 2.4) - 0.055
                }
        }
        fn seen(colour: Vec3) -> f32 {
            let lit = vec3(
                straight(colour.x) * FLOOR.x,
                straight(colour.y) * FLOOR.y,
                straight(colour.z) * FLOOR.z,
            );

            0.2126 * lit.x + 0.7152 * lit.y + 0.0722 * lit.z
        }

        // the wear is drawn on a white picture, so what goes over the carpet
        // is its own colour and nothing else
        let wear = 0.2126 * WORN.x + 0.7152 * WORN.y + 0.0722 * WORN.z;
        let over = |under: Vec3| WORN.w * wear + (1.0 - WORN.w) * seen(under);

        let (ground, thread) = (crate::carpet::ground(), crate::carpet::thread());
        let lift = shown(over(ground)) - shown(seen(ground));
        let mute = over(thread) / seen(thread);

        assert!(
            lift > 12.0 && lift < 35.0,
            "the wear lifts the carpet's ground by {:.1} of 255",
            lift
        );
        assert!(
            mute > 0.6 && mute < 0.9,
            "and takes its brightest thread to {:.2} of itself",
            mute
        );
    }

    /// Spec 0003: every line of text sits inside its plate.
    ///
    /// The text is drawn straight over whatever the room is doing, and the
    /// room is sometimes a neon sign four feet from your face or a pale table
    /// under a lamp. Which bit of the building is behind a line is not
    /// something the line can know, so it brings its own background.
    ///
    /// Both blocks, laid out two different ways. The one that was hardest to
    /// read was the centred pair under the sight, and the first plate written
    /// for this only went under the corner.
    /// Spec 0378: the room's own standing line leaves the keys to the
    /// card and keeps the three facts a person walking in needs.
    ///
    /// **Both halves, because either one alone is easy to pass.** A line
    /// cut to nothing names no key, and a line that kept every word names
    /// four.
    #[test]
    fn the_tesseracts_line_leaves_the_keys_to_the_card() {
        for key in [
            "WASD", "Escape", "Enter", "arrow", "Shift", "Space", "mouse",
        ] {
            assert!(
                !super::TESSERACT_HELP.contains(key),
                "the room's line still names {}: {:?}",
                key,
                super::TESSERACT_HELP
            );
        }

        for fact in [
            "Each wall shows",
            "four squares in your hand",
            "The floor is",
        ] {
            assert!(
                super::TESSERACT_HELP.contains(fact),
                "the room's line lost {:?}: {:?}",
                fact,
                super::TESSERACT_HELP
            );
        }
    }

    #[test]
    fn every_line_of_text_sits_on_its_plate() {
        let help = [HELP, SYSTEM_HELP, WINK, SYSTEM_NOTE];
        let window = (1600.0f32, 1200.0f32);

        for many in 1..=help.len() {
            let laid: Vec<(Vec2, &str, f32, Face)> = help[..many]
                .iter()
                .copied()
                .enumerate()
                .map(|(n, words)| (says_at(n, SAYS_SIZE), words, SAYS_SIZE, SAYS_FACE))
                .collect();

            inside(&laid, false, "the corner");
        }

        let placed = said(
            window,
            vec![
                (
                    String::from("ball and chain"),
                    PROMPT_SIZE,
                    PROMPT_INK,
                    NAME_FACE,
                ),
                (
                    String::from("27 of 27 standing. Swing the ball with arrow keys."),
                    DETAIL_SIZE,
                    DETAIL_INK,
                    SAYS_FACE,
                ),
            ],
        );
        let laid: Vec<(Vec2, &str, f32, Face)> = placed
            .iter()
            .map(|line| (line.at, line.say.as_str(), line.size, line.face))
            .collect();

        for many in 1..=laid.len() {
            inside(&laid[..many], true, "the prompt");
        }
    }

    /// Every line of a block falls inside the plate, and the line is round it.
    fn inside(lines: &[(Vec2, &str, f32, Face)], centred: bool, what: &str) {
        let plate = plate_round(lines, centred).expect("a plate");

        for (at, words, size, face) in lines.iter() {
            let room = blitzkit::text::room_for_in(words, *size, *face);
            let from = if centred {
                vec2(at.x - room.x * 0.5, at.y)
            } else {
                *at
            };

            // the plate is given as a middle, so it runs half its size either
            // way from there
            let low = plate.at - plate.size * 0.5;
            let high = plate.at + plate.size * 0.5;

            assert!(
                low.x <= from.x + 1e-4 && low.y <= from.y + 1e-4,
                "{} with {} lines: one starts outside the plate",
                what,
                lines.len()
            );
            assert!(
                high.x >= from.x + room.x - 1e-4 && high.y >= from.y + room.y - 1e-4,
                "{} with {} lines: one runs off the plate",
                what,
                lines.len()
            );
        }

        assert!(
            plate.line_size.x > plate.size.x && plate.line_size.y > plate.size.y,
            "{}: the line is not round the plate",
            what
        );
    }

    /// Spec 0003: a line under the sight that wraps still sits on its plate,
    /// at every window this building gets drawn in.
    ///
    /// The fault this is written for, in Jake's words, from the browser
    /// build standing at the test rig: the text in the middle vertical part
    /// of the screen runs off its background. The renderer wrapped the line
    /// to three rows and `room_for` measured the string it was handed, which
    /// is one row, so the plate was one row tall and two of the three rows
    /// were drawn over the room.
    ///
    /// The line here is the one he was reading, because a test written with
    /// a short line is a test that passes on a fault this size: the one above
    /// did.
    ///
    /// **Repeated until it wraps, which the plain face made necessary.**
    /// Arcade spec 0110 set this line in a narrower face, and his line then
    /// fitted one row at 1600 across and wider, where the assertion below
    /// caught it and said so. His words are still the unit; what is repeated
    /// is how many of them, because a window this line fits is a window this
    /// test checks nothing at.
    #[test]
    fn a_wrapped_line_sits_on_its_plate() {
        let his = "13824 cubes, one mesh. Up and down change how many, enter \
                   changes how they are drawn. 548 draws, 2.30 ms of work.";

        for window in [
            (640.0f32, 480.0f32),
            (1280.0, 800.0),
            (1600.0, 1200.0),
            (2560.0, 1440.0),
        ] {
            let mut long = String::from(his);

            while blitzkit::text::room_for_in(&long, DETAIL_SIZE, SAYS_FACE).x
                <= prompt_bounds(window).x
            {
                long = format!("{} {}", long, his);
            }

            let said = said(
                window,
                vec![
                    (String::from("test rig"), PROMPT_SIZE, PROMPT_INK, NAME_FACE),
                    (long, DETAIL_SIZE, DETAIL_INK, SAYS_FACE),
                ],
            );
            let laid: Vec<(Vec2, &str, f32, Face)> = said
                .iter()
                .map(|line| (line.at, line.say.as_str(), line.size, line.face))
                .collect();

            // it does wrap at this size, or this test is checking nothing
            assert!(
                said[1].say.contains('\n'),
                "{:?} does not wrap the line at all",
                window
            );

            // and every row of it is inside the bounds the renderer wraps
            // to, which is what makes these rows the rows it draws. A plate
            // measured off rows nobody draws is the same fault wearing a
            // different hat.
            for (_, say, size, face) in laid.iter() {
                assert!(
                    blitzkit::text::room_for_in(say, *size, *face).x
                        <= prompt_bounds(window).x + 1e-3,
                    "at {:?} the renderer will wrap this again and the plate will not know",
                    window
                );
            }

            inside(&laid, true, "the wrapped prompt");

            // the detail begins under the whole of the name rather than a
            // fixed step down, which is what keeps a long name off it
            let over = blitzkit::text::room_for(&said[0].say, PROMPT_SIZE).y;

            assert!(
                said[1].at.y >= said[0].at.y + over.min(PROMPT_STEP) - 1e-4,
                "the detail is drawn through the name"
            );

            // and the whole block is on the window, which is the other half
            // of running off a background
            let plate = plate_round(&laid, true).expect("a plate");
            let low = plate.at - plate.size * 0.5;
            let high = plate.at + plate.size * 0.5;

            assert!(
                low.x > 0.0 && high.x < window.0,
                "at {:?} the plate runs off the side, {:.0} to {:.0}",
                window,
                low.x,
                high.x
            );
            assert!(
                high.y < window.1,
                "at {:?} the plate runs off the bottom at {:.0}",
                window,
                high.y
            );
        }
    }

    /// Nothing to plate is no plate, rather than a dot in the corner.
    #[test]
    fn no_words_is_no_plate() {
        assert!(plate_round(&[], false).is_none());
    }

    /// The plate is a shade with a line round it, not a bar across the top.
    #[test]
    fn the_plate_is_a_shade_and_not_a_bar() {
        // The bounds are off the measurements in `PLATE`'s own note and not
        // off what the number looks like: these quads blend before the
        // tonemap, so 0.9 here is a plate you can still see the room
        // through rather than the bar the old upper bound took it for.
        assert!(
            PLATE.w > 0.75 && PLATE.w < 0.98,
            "a plate at {} alpha is either nothing or a bar",
            PLATE.w
        );
        assert!(
            PLATE.x < 0.1 && PLATE.y < 0.1 && PLATE.z < 0.1,
            "the plate is not dark: {:?}",
            PLATE
        );
        assert!(
            PLATE_LINE.w > 0.05 && PLATE_LINE.w < PLATE.w,
            "the line round it is either invisible or heavier than the shade"
        );

        // and it fits the words, so it cannot be the width of the window
        let narrow =
            plate_round(&[(Vec2::ZERO, "short", SAYS_SIZE, SAYS_FACE)], false).expect("a plate");
        let wide = plate_round(
            &[(
                Vec2::ZERO,
                "a good deal longer than that one was",
                SAYS_SIZE,
                SAYS_FACE,
            )],
            false,
        )
        .expect("a plate");

        assert!(
            wide.size.x > narrow.size.x,
            "the plate does not follow the words"
        );
    }

    const WINDOW: (f32, f32) = (1280.0, 800.0);

    /// How far apart lit and unlit have to be before the difference reads from
    /// across the room.
    ///
    /// Held here rather than beside the colours, so tuning a colour cannot
    /// quietly undo the point of spec 0003: 0.78 against 1.0 was the right
    /// direction and still invisible.
    const WORTH_SEEING: f32 = 0.4;

    /// Spec 0003: the sight is in the middle of the window.
    ///
    /// Within half a line vertically, since text hangs from its baseline and
    /// the glyph is lifted to sit on the middle rather than under it.
    #[test]
    fn the_sight_is_in_the_middle() {
        let at = sight_at(WINDOW);

        assert!(
            (at.x - WINDOW.0 * 0.5).abs() < 1e-3,
            "sight is at x {} for a window {} wide",
            at.x,
            WINDOW.0
        );
        assert!(
            (at.y - WINDOW.1 * 0.5).abs() <= SIGHT_SIZE * 0.5,
            "sight is at y {} for a window {} high",
            at.y,
            WINDOW.1
        );
    }

    /// Spec 0003: and it stays there when the window changes size.
    #[test]
    fn the_sight_follows_a_resize() {
        for window in [
            (800.0, 600.0),
            (1280.0, 800.0),
            (2560.0, 1440.0),
            (640.0, 480.0),
        ] {
            let at = sight_at(window);

            assert!(
                (at.x - window.0 * 0.5).abs() < 1e-3,
                "{:?} put the sight at x {}",
                window,
                at.x
            );
            assert!(
                (at.y - window.1 * 0.5).abs() <= SIGHT_SIZE * 0.5,
                "{:?} put the sight at y {}",
                window,
                at.y
            );
        }
    }

    /// Spec 0003: the sight is drawn whether or not it is on anything, so the
    /// dim one has to survive a light wall.
    #[test]
    fn the_dim_sight_is_still_there() {
        let dim = sight_colour(false);

        assert!(dim.w > 0.3, "at {} alpha there is nothing to see", dim.w);

        let sight = sight_at(WINDOW);
        assert!(
            shadow_at(sight) != sight,
            "the sight has no shadow to stand against a light wall"
        );
    }

    /// Spec 0003: the prompt is readable against the thing it lands on, which
    /// is the brightest thing in the room.
    ///
    /// It used to answer that with a drop shadow of itself, and this test used
    /// to check the shadow. The shadow is gone: a shade with a line round it
    /// does the same job and does it over a pale table as well as a dark one,
    /// and two mechanisms for one job is one too many. The test kept its name
    /// and changed what it reads, because the name is the promise and the
    /// shadow was only ever how it was kept.
    #[test]
    fn the_prompt_carries_its_own_background() {
        let window = (1280.0f32, 800.0f32);
        let placed = said(
            window,
            vec![
                (
                    String::from("a thing with a name"),
                    PROMPT_SIZE,
                    PROMPT_INK,
                    NAME_FACE,
                ),
                (
                    String::from("and a line saying what to press"),
                    DETAIL_SIZE,
                    DETAIL_INK,
                    SAYS_FACE,
                ),
            ],
        );
        let laid: Vec<(Vec2, &str, f32, Face)> = placed
            .iter()
            .map(|line| (line.at, line.say.as_str(), line.size, line.face))
            .collect();
        let plate = plate_round(&laid, true).expect("a plate");

        assert!(
            plate.size.x > 0.0 && plate.size.y > 0.0,
            "the prompt has no plate under it"
        );
        assert!(
            PLATE.w > 0.5,
            "a plate at {} alpha is not a background",
            PLATE.w
        );
        assert!(
            PLATE.x + PLATE.y + PLATE.z < sight_colour(true).truncate().element_sum(),
            "the plate is no darker than what it sits under"
        );
    }

    /// Spec 0003: a line under the sight wraps rather than running off both
    /// edges of the window.
    #[test]
    fn a_long_line_is_held_inside_the_window() {
        for window in [(640.0, 480.0), (1280.0, 800.0), (2560.0, 1440.0)] {
            let wide = prompt_bounds(window).x;

            assert!(
                wide < window.0,
                "{:?} lets a line use {} of its width",
                window,
                wide
            );
            assert!(
                wide > window.0 * 0.25,
                "{:?} leaves no room to read",
                window
            );
        }
    }

    /// Spec 0109: the prompt sits at the foot of the window, and its plate
    /// is clear of the sight rather than under it.
    ///
    /// **It was spec 0003's "under the sight" until Jake played it.** What
    /// is under the sight is also the thing the sight is on, so the plate
    /// covered the toy it was naming. His words: it covers the actual thing
    /// it describes, it could be at the bottom of the screen.
    ///
    /// The gap is the claim and not the anchor. Pinning the foot alone
    /// passes for a block that is also tall enough to reach the middle,
    /// which is the way this would come back.
    #[test]
    fn the_prompt_sits_at_the_foot_and_clear_of_the_sight() {
        for window in [(640.0f32, 480.0f32), (1280.0, 800.0), (2560.0, 1440.0)] {
            let placed = said(
                window,
                vec![
                    (String::from("kociemba"), PROMPT_SIZE, PROMPT_INK, NAME_FACE),
                    (
                        String::from("Left or right turns this face."),
                        DETAIL_SIZE,
                        DETAIL_INK,
                        SAYS_FACE,
                    ),
                ],
            );
            let laid: Vec<(Vec2, &str, f32, Face)> = placed
                .iter()
                .map(|line| (line.at, line.say.as_str(), line.size, line.face))
                .collect();
            let plate = plate_round(&laid, true).expect("a plate");
            let sight = sight_at(window);

            assert!(
                placed[1].at.y > placed[0].at.y,
                "at {:?} the second line is not under the first",
                window
            );
            assert!(
                (placed[0].at.x - window.0 * 0.5).abs() < 1e-3,
                "at {:?} the prompt is not down the middle",
                window
            );

            // it ends near the foot, rather than wherever the middle left it
            let foot = plate.at.y + plate.size.y * 0.5;

            assert!(
                foot < window.1 && window.1 - foot < PROMPT_FOOT * 2.0,
                "at {:?} the plate ends at {:.0} of {:.0}",
                window,
                foot,
                window.1
            );

            // and the sight, with the thing it is on, is left alone
            let top = plate.at.y - plate.size.y * 0.5;

            assert!(
                top > sight.y + SIGHT_SIZE,
                "at {:?} the plate reaches {:.0} and the sight is at {:.0}",
                window,
                top,
                sight.y
            );
        }
    }

    /// Spec 0003: the sight answers you by brightening.
    #[test]
    fn the_sight_brightens_on_something() {
        let on = sight_colour(true);
        let off = sight_colour(false);

        assert!(on.w > off.w, "it is no more solid on something");
        assert!(
            on.x + on.y + on.z > off.x + off.y + off.z,
            "it is no brighter on something"
        );
    }

    /// Spec 0003: the one you are pointing at is brighter, body and screen
    /// both.
    #[test]
    fn the_one_you_point_at_is_brighter() {
        let lit = look_of(true, true);
        let not = look_of(true, false);

        assert!(
            lit.screen.x > not.screen.x,
            "the lit screen is {} against {}",
            lit.screen.x,
            not.screen.x
        );
        assert!(
            lit.body.x > not.body.x && lit.body.y > not.body.y && lit.body.z > not.body.z,
            "the lit body is {} against {}",
            lit.body,
            not.body
        );
    }

    /// Spec 0003: and far enough brighter to read across the room.
    ///
    /// The number rather than the direction, because spec 0001 had the
    /// direction right and still could not be seen.
    #[test]
    fn the_difference_is_worth_seeing() {
        let lit = look_of(true, true);
        let not = look_of(true, false);

        assert!(
            lit.screen.x - not.screen.x >= WORTH_SEEING,
            "the screens are {} apart, which spec 0003 says is not enough",
            lit.screen.x - not.screen.x
        );
    }

    /// Spec 0003: a shape says which one it is and does not say press.
    ///
    /// Held as a fraction of a cabinet's step rather than as a number of its
    /// own, since what matters is that the two do not read as the same offer.
    /// They were 0.51 and 0.58, near enough the same, and a shape that comes
    /// on like a cabinet and then does nothing is the promise an unbuilt
    /// cabinet is kept dark to avoid making.
    #[test]
    fn a_shape_answers_more_quietly_than_a_cabinet() {
        let shapes = shape_colour(true, false).x - shape_colour(false, false).x;
        let cabinets = look_of(true, true).screen.x - look_of(true, false).screen.x;

        assert!(
            shapes > 0.05,
            "a step of {} does not say which one the name belongs to",
            shapes
        );
        assert!(
            shapes < cabinets * 0.5,
            "a shape steps {} against a cabinet's {}, which reads as the same offer",
            shapes,
            cabinets
        );
    }

    /// Spec 0003: the room's surfaces are told apart.
    ///
    /// Floor, walls and plinths were one colour at four brightnesses, every
    /// one between 0.12 and 0.24 of the same hue, and a plinth was the wall
    /// behind it exactly. The room read as a grey box and the row of shapes
    /// had nothing to stand against.
    #[test]
    fn the_room_is_not_one_colour() {
        let body = look_of(true, false).body;
        let surfaces = [("wall", WALL), ("plinth", PLINTH), ("cabinet", body)];

        for (n, (name, one)) in surfaces.iter().enumerate() {
            for (other_name, other) in surfaces.iter().skip(n + 1) {
                let apart = (one.truncate() - other.truncate()).abs().max_element();
                assert!(
                    apart > 0.03,
                    "{} and {} are {} apart, which is the same colour",
                    name,
                    other_name,
                    apart
                );
            }
        }

        // and the carpet's own ground is darker than anything standing on it,
        // so what stands on it reads as standing on it. FLOOR is a tint on a
        // texture now rather than the floor's colour, so the ground is where
        // the floor's darkness actually lives.
        let ground = crate::carpet::ground();
        for (name, one) in surfaces {
            assert!(
                ground.element_sum() < one.truncate().element_sum(),
                "the carpet's ground {:?} is no darker than the {}",
                ground,
                name
            );
        }
    }

    /// Spec 0003: the light itself has a colour, warm above and cool below.
    ///
    /// A pure white sun over a neutral fill is what made the room grey: under
    /// a neutral light a tinted surface comes back the colour it started as,
    /// so tinting the walls first did nothing.
    /// How warm a light is: how much more red it carries than blue. Negative
    /// is cool, nought is the neutral that greyed the room.
    fn warmth(light: Vec3) -> f32 {
        light.x - light.z
    }

    #[test]
    fn the_light_is_not_neutral() {
        assert!(
            warmth(SUN) > 0.1,
            "the sun is {:?}, which is neutral enough to grey the room",
            SUN
        );
        assert!(
            warmth(FILL) < -0.05,
            "the fill is {:?}, which does not cool what the sun misses",
            FILL
        );
    }

    /// Spec 0003: a band keeps its game's colour rather than burning white.
    ///
    /// A tint off a picture is pale, and multiplying a pale colour up puts
    /// every channel past 1 and the screen clamps all three. The first build
    /// of this gave thirteen white tubes.
    #[test]
    fn a_band_burns_in_its_own_colour() {
        let green = neon_of(glam::vec3(0.5, 1.0, 0.75)).truncate();

        assert!(
            green.y > green.x * 2.0,
            "a green picture gave a band of {:?}",
            green
        );
        assert!(green.y > 1.0, "the band does not glow: {:?}", green);
        assert!(
            green.x < 1.0,
            "every channel is past 1, so it clamps to white: {:?}",
            green
        );

        // and a picture with no colour in it lights a white tube
        let grey = neon_of(Vec3::splat(0.6)).truncate();
        assert!(
            (grey.x - grey.y).abs() < 1e-4 && grey.x > 1.0,
            "a colourless picture gave {:?}",
            grey
        );
    }

    /// Spec 0003: a screenshot lends its own colour and not its brightness.
    #[test]
    fn a_picture_lends_a_tint_rather_than_a_light() {
        use blitzkit::texture::TextureData;

        // a dim green picture and a bright one lend the same colour
        let dim = TextureData::from_pixels(1, 1, vec![0, 60, 0, 255]);
        let bright = TextureData::from_pixels(1, 1, vec![0, 255, 0, 255]);
        let apart = (glow_of(&dim) - glow_of(&bright)).abs().max_element();

        assert!(apart < 1e-3, "the dim one lends {:?}", glow_of(&dim));
        assert!(
            (glow_of(&bright).max_element() - 1.0).abs() < 1e-3,
            "a tint should reach 1.0 somewhere"
        );

        // and a black one lends white rather than nothing at all
        let black = TextureData::from_pixels(1, 1, vec![0, 0, 0, 255]);
        assert_eq!(glow_of(&black), Vec3::ONE);
    }

    /// Spec 0003: one that will not run never lights up, however long you
    /// point at it.
    #[test]
    fn an_unbuilt_cabinet_stays_dark() {
        let pointed = look_of(false, true);
        let not = look_of(false, false);

        assert_eq!(pointed, not, "pointing at an unbuilt cabinet changed it");
        assert!(
            pointed.body.x < look_of(true, false).body.x,
            "it is no darker than one that can be played"
        );
        assert!(
            pointed.screen.x < look_of(true, true).screen.x,
            "its screen is as bright as a lit one"
        );
    }
}

/// The colours of the rooms spec 0063 parked.
///
/// **Here rather than deleted, and here rather than loose above.** Nothing
/// in the building draws with any of these, so they would each be a
/// warning, and a palette carrying colours for rooms that are not in the
/// building reads like a palette with dead entries in it. These are tuned
/// values that took rounds of looking to settle: the hotel's corridor is a
/// hotel at night rather than an office, the register's wall is a page, and
/// the imaginarium's three frames are told apart by what they are made of.
/// Whoever brings those rooms back wants them.
#[allow(dead_code)]
pub mod parked {
    use glam::{vec4, Vec4};

    /// Where the first line of help sits, how big it is drawn and how far apart
    /// the lines are.
    ///
    /// One account of all three. They were three: a line at twenty, a line at
    /// forty-four, and nothing saying the second was the first plus a line.
    /// The bar on the end of a line somebody is typing. Spec 0059.
    ///
    /// **It does not blink.** A blink is a timer, a redraw and a rule about
    /// how fast, and it says nothing the bar does not say standing still.
    pub const CARET: &str = "_";

    /// The hotel, through the gallery's other door. Spec 0029.
    ///
    /// Warmer and dimmer than the back room opposite, which is concrete and a
    /// working light. This is a corridor at night, and aleph's own spec is called
    /// "The night".
    pub const HOTEL_WALL: Vec4 = vec4(0.33, 0.29, 0.26, 1.0);

    pub const HOTEL_FLOOR: Vec4 = vec4(0.19, 0.16, 0.15, 1.0);

    pub const HOTEL_CEILING: Vec4 = vec4(0.13, 0.12, 0.12, 1.0);

    /// A door, which is the one warm thing in the corridor with a light on it.
    pub const HOTEL_DOOR: Vec4 = vec4(0.46, 0.30, 0.20, 1.0);

    /// The plaque beside it: white numbers on black, because the engine draws
    /// text light on dark and a plaque is what that looks like anyway.
    pub const HOTEL_PLAQUE: Vec4 = vec4(0.85, 0.86, 0.92, 1.0);

    /// And the light under a shut door.
    ///
    /// **Not past one on every channel.** It was (2.1, 1.72, 1.15), which is a
    /// warm colour and came out white: every channel over one clips to white on
    /// the way to the screen, so the warmth was in the numbers and nowhere else.
    /// Only the red is well past one now, and the strip reads as a lamp in a room
    /// rather than as a tile.
    pub const HOTEL_LIGHT: Vec4 = vec4(1.85, 1.28, 0.62, 1.0);

    /// The runner down the corridor, the skirting and the rail, and the sconces.
    ///
    /// A red carpet, dark enough to be a floor at night rather than a stripe.
    pub const HOTEL_RUNNER: Vec4 = vec4(0.26, 0.11, 0.12, 1.0);

    pub const HOTEL_TRIM: Vec4 = vec4(0.24, 0.21, 0.19, 1.0);

    pub const HOTEL_SCONCE: Vec4 = vec4(0.30, 0.27, 0.22, 1.0);

    /// And the shade's mouth, which is the lit part and the only thing in the
    /// corridor besides the door strips that is past one.
    pub const HOTEL_SHADE: Vec4 = vec4(2.4, 1.9, 1.25, 1.0);

    /// The register behind the blank door. Spec 0031.
    ///
    /// Paler and colder than the corridor it is off, because it is an office
    /// rather than somewhere anybody sleeps, and because what is on its far wall
    /// has to be read.
    pub const REGISTER_WALL: Vec4 = vec4(0.40, 0.39, 0.37, 1.0);

    pub const REGISTER_FLOOR: Vec4 = vec4(0.22, 0.21, 0.20, 1.0);

    pub const REGISTER_CEILING: Vec4 = vec4(0.16, 0.16, 0.17, 1.0);

    /// A character in the book, and the one on the diagonal, which is the only
    /// thing in that room past one.
    /// The one door with no number, which is not a bedroom door. Spec 0031.
    ///
    /// **It had a blank plaque and read as a fault**, because that is exactly
    /// what a fault looked like: the morning this was built, room 104's plaque
    /// came out blank because its texture was never made. Jake walked the
    /// corridor and reported the deliberate one as a bug. The same pixels cannot
    /// mean "this is the register" and "the number failed to draw".
    ///
    /// So it has no plaque at all now and is painted rather than veneered, which
    /// is what a door that is not a room looks like in a building like this.
    pub const REGISTER_DOOR: Vec4 = vec4(0.30, 0.33, 0.33, 1.0);

    /// The room number at the start of each row of the register, which is what
    /// says the rows are rooms. Spec 0031.
    pub const REGISTER_ROOM: Vec4 = vec4(0.58, 0.62, 0.70, 1.0);

    pub const REGISTER_MARK: Vec4 = vec4(0.72, 0.73, 0.78, 1.0);

    /// The cell on the diagonal that the walk has taken.
    pub const REGISTER_DIAGONAL: Vec4 = vec4(1.9, 1.42, 0.72, 1.0);

    /// And the part of it the walk has not reached yet.
    ///
    /// **A path rather than a trail.** Spec 0031 lit the whole diagonal from the
    /// moment you walked in, so walking the room changed nothing on the wall and
    /// Jake said he could see no actions in it. Ahead of the walk a cell is only
    /// marked out, enough to show there is a way through the page. Behind it the
    /// cell is `REGISTER_DIAGONAL` and plainly taken.
    pub const REGISTER_AHEAD: Vec4 = vec4(0.62, 0.55, 0.40, 1.0);

    /// The rule drawn through a row the walk has ruled out. Spec 0052.
    ///
    /// **The colour the diagonal is, and not the colour the marks are.** The
    /// rule is what the mark you took says about the row you took it from, so
    /// it reads as coming from the diagonal rather than as a change to the
    /// entry.
    ///
    /// **And past one, which the first version was not.** It was 0.95 and
    /// unlit, on the reasoning that ink on a page is not a thing switched on.
    /// That reasoning was wrong about this room: it is dark, the marks around
    /// it carry their own brightness, and an unlit box standing proud of them
    /// came out as a shadow band across the rows rather than a line through
    /// them. Photographed and looked at, which is the only way that shows.
    /// Well under `REGISTER_DIAGONAL` at 1.9, because that is a lit figure a
    /// cell wide and this is a line a metre long.
    pub const REGISTER_RULED: Vec4 = vec4(1.25, 0.94, 0.48, 1.0);

    /// What the imaginarium over the hall is made of. Spec 0037.
    ///
    /// **Paler than anything below it**, because it is the only room in this
    /// building with nothing above it and the light should say so. Everything
    /// else here is a cellar, a corridor at night or a hall lit in pools.
    pub const ALOFT_WALL: Vec4 = vec4(0.56, 0.55, 0.52, 1.0);

    /// The three faces somebody is standing on, which are not the three over
    /// somebody's head.
    ///
    /// **A floor you can tell from the walls**, which is the first thing this
    /// project's own note on furnishing a room asks for and the one this room
    /// never had: all six faces were `ALOFT_WALL` and the picture came out one
    /// value from end to end. Darker than the wall and lighter than the worn
    /// path on it, so the three planes step away from each other and the wear
    /// still reads as wear.
    pub const ALOFT_FLOOR: Vec4 = vec4(0.44, 0.43, 0.40, 1.0);

    pub const ALOFT_CEILING: Vec4 = vec4(0.70, 0.69, 0.66, 1.0);

    /// The piers over each frame's head, which are pilasters up a wall to the
    /// two frames that read that face as a wall.
    ///
    /// A shade off the face they stand on rather than a colour of their own. A
    /// long wall with nothing breaking it is one slab, and what breaks it is the
    /// shadow down the side of each pier: the step in tone is there to keep them
    /// from disappearing where the light is flat, not to make them a feature.
    pub const ALOFT_PIER: Vec4 = vec4(0.63, 0.62, 0.59, 1.0);

    pub const ALOFT_TREAD: Vec4 = vec4(0.47, 0.45, 0.42, 1.0);

    pub const ALOFT_LANDING: Vec4 = vec4(0.40, 0.39, 0.37, 1.0);

    /// Past each of the three doors, per spec 0038.
    ///
    /// **Not black.** Nothing in this engine is lit to nothing, so a true black
    /// panel reads as a hole in the picture rather than as a room with its light
    /// off. Dark enough to be somewhere else and light enough to be somewhere.
    pub const ALOFT_DARK: Vec4 = vec4(0.10, 0.10, 0.11, 1.0);

    /// The way worn across each frame's own floor, per spec 0038. Darker than
    /// the floor it is on, because what it has to do is say where the floor is.
    pub const ALOFT_PATH: Vec4 = vec4(0.33, 0.32, 0.31, 1.0);

    /// The border laid round each frame's floor, per spec 0038. A half step
    /// down from the floor it is laid on, and lighter than the way worn across
    /// it: the border is what the floor is, the path is what has happened to
    /// it.
    pub const ALOFT_BORDER: Vec4 = vec4(0.60, 0.59, 0.55, 1.0);

    /// The casing round each door, per spec 0038. Darker than the wall and
    /// lighter than what is behind the opening, so the three read as three.
    pub const ALOFT_CASE: Vec4 = vec4(0.28, 0.26, 0.24, 1.0);

    /// The way up to it, per spec 0037. The stair is the nook's own joinery and
    /// the shaft above the ceiling is the imaginarium's stone, so the climb
    /// changes under you about halfway.
    ///
    /// **Stone all the way was the first build and it read as plaster.** A pale
    /// flight standing in a panelled room full of books is the one thing in the
    /// nook that is not made of wood, and the spec asks for a way up that is
    /// ordinary. A library has a timber stair in it.
    pub const ASCENT_TREAD: Vec4 = vec4(0.30, 0.18, 0.11, 1.0);

    /// What the register's one sconce is made of, which is the same brass as the
    /// hotel's next door.
    pub const REGISTER_SCONCE: Vec4 = vec4(0.42, 0.33, 0.17, 1.0);

    pub const REGISTER_SHADE: Vec4 = vec4(1.85, 1.3, 0.7, 1.0);
}
