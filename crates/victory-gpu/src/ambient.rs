//! A stand-in for the indirect light the title traces rays for.
//!
//! With the ray-tracing structure builder off (`crate::pipeline::builder_runs`)
//! the title's rays find nothing. Its program that resolves the diffuse light
//! of its screen probes (`CS_ScreenProbes_TemporalResolve_*`) then leaves the
//! sky's light outdoors, nothing indoors (walls are black where no lamp or
//! sun reaches) and, in blocks of the picture's tiles, what the probes'
//! memory held. Right after that program the light is raised where the
//! title's is missing and bounded where it stands out (below).
//!
//! That a stand-in can be put there, and in which of the program's images,
//! is beloooo's find (VIctory-Belobug-AMD, 06031237, 4f45ab88, cd9f78ce,
//! GPL-3.0-or-later), which puts a constant there, shaded in creases from the
//! scene's depth. The estimate here is worked out from the frame instead, so
//! it follows the hour, the room and its lamps by itself: the light the
//! visible surfaces send out (the title keeps it for its own screen traces:
//! `CS_CacheScreenSpaceRadiance`, the frame before) is averaged in 64x36
//! cells, and every point gets the mean of the cells weighted by the share of
//! its surroundings they cover, as a directional value (first-order harmonics
//! at 160x90 points, taken between them by depth).
//!
//! What it assumes: what is not on screen sends out what is (with a slow
//! mean of the last seconds, so that turning into a dark corner is not black
//! at once). No occlusion but the creases'.
//!
//! Bright regions light their surroundings, not the whole view. At night a
//! lit sign or sculpture coming into view is tens of times brighter than
//! the street; counted in full it lifted the light everywhere, and the slow
//! mean let it sink back ("pumping"). So no cell counts for more than the
//! tenth brightest of the cells or four times the middle one, whichever is
//! more; what it has above that lights only points near it (weighted by
//! closeness on top of the share of the surroundings). And rises are slow:
//! the slow mean follows rises four times slower than falls, and while the
//! cells as they are now are brighter than it, they are scaled down to it,
//! so the light rises as the slow mean does and falls at once.
//!
//! That fails when the screen shows little of what lights the place: out of
//! doors, looking down at the road, the screen is dark asphalt and the
//! estimate falls to a fraction of the sky's light, which the title's probes
//! hold whichever way the camera looks. So the estimate never darkens what
//! the title computed; its own light decides. Each frame its resolve's
//! output is tallied at the 160x90 points (four places each, not the sky,
//! not the magenta garbage) and its median taken: the title's typical light
//! (0 indoors, where it leaves black; the sky's light out of doors). Then:
//! - bound: what it left counts up to `most` (4) times the estimate or its
//!   typical light, whichever is more. Only what stands out of both is
//!   garbage (blocks of other memory); out of doors nothing it computed is
//!   bounded by a view that changed.
//! - raise: by the share of the estimate its typical light does not give
//!   (indoors all of it, as before), and at pixels far below its typical
//!   light (blocks it left black). Out of doors the sky's light already
//!   there is not raised.
//! - for `fresh` seconds after a jump of the light around (below), its
//!   typical light counts for nothing at first, as its history holds the
//!   place before.
//!
//! Indoors the typical light is 0 and all is as the estimate alone made it.
//! The reflections and the air use it too (below).
//!
//! `VICTORY_AMBIENT`:
//! - unset or `0`/`off`: the title's own output.
//! - a number: that share of the estimate (1: all of it).
//! - `constant:<level>`: the constant, as beloooo's fork has it.
//!
//! `VICTORY_AMBIENT_SHADE=<strength>,<radius in metres>` sets the creases.
//!
//! The air of a room is lit by the same probes: without rays they hold the
//! sky's light indoors too, a brown veil at sunset. `VICTORY_AMBIENT_AIR`
//! bounds what the air scatters by a multiple of the light around, or of the
//! title's typical light if that is more.
//!
//! Reflections. The light surfaces reflect is one image of the picture's
//! size (R9G9B9E5): the probes' resolve writes it for rough surfaces, then
//! the title traces reflection rays for smooth ones (`CS_RayPrePass_Opaque_SSR`,
//! `CS_RaytraceVBuffer_*`, `CS_RaytracingResolve` for the hits, `CS_RayMiss`
//! and `CS_ResolveScreenSpace`), filters them (`CS_SpatialFilter*`) and
//! resolves them over time (`CS_TemporalResolve2_Opaque_FrameStatistics`),
//! which writes that image; it is copied to the one lighting reads and kept
//! for the next frame. Without rays every miss is the sky's light: indoors a
//! wooden floor shows a bright, speckled blue-white sky. Right after that
//! resolve, `VICTORY_REFLECT_STANDIN=<share>` bounds what each pixel
//! reflects by a multiple (`VICTORY_REFLECT_STANDIN_MOST`, 2) of the light
//! that comes from the reflected direction, by the same estimate as above
//! (its harmonics taken in that direction instead of the normal's), except
//! the share of that direction where the sky is seen (cells at the far
//! plane; for directions back towards the eye, by bands of height of the
//! whole view), where the title's value stays. A view out of doors keeps the
//! title's reflections altogether: one with sky in more than a few
//! hundredths of it, or, whichever way the camera looks, one where the
//! title's typical diffuse light (above) is a fair part of the light the
//! screen shows (from a tenth to a quarter of the cells' slow mean; 1.40
//! by day in capture-3, 0.40 at night in capture-1, about 0 indoors, where
//! it leaves black). Looking down at the road has no sky in the view, but
//! the title's light is still the sky's. Nor is the bound ever below `most`
//! times the typical light. `VICTORY_REFLECT_STANDIN_LEAST`
//! (0) raises what is darker than that share of the estimate. It needs the
//! estimate (`VICTORY_AMBIENT=<share>`, not a constant) and is off while
//! the builder runs.
//!
//! Out of doors only where the title's light is the sky's
//! (`VICTORY_REFLECT_SKYLIT`, on). Glowing eyes in cutscenes (capture-1 of
//! D:, a dim, warm room with a window): eyes are lit in the title's tiled
//! lighting by their own material program
//! (`TL_PS_NoDir_PBR_MATERIAL_EYE_WETNESS`, list 200) and then
//! `PS_SSSResolve`; the first reads, at its pixel, the reflections the
//! lighting reads (#2335, copied from the resolve's #2930) and the diffuse
//! light (#2345). The eye is smooth, so its reflection is a traced ray's,
//! and without rays a miss: the resolve left (3.56, 8.44, 21.6) at the left
//! eye, the sky, while the diffuse light there was a warm (0.13, 0.11,
//! 0.09). The bound above did not act: the title's typical light was 0.094
//! against a screen's slow mean of 0.245 (ratio 0.38: its screen traces find
//! the lamp-lit room), so the view counted as out of doors. A view's own
//! light against the screen's does not tell a lit room from out of doors;
//! against the sky it does: out of doors the title's probes' rays that miss
//! see the sky, so their light is a fair part of its sky probe's (the cube
//! `CS_RayMiss` samples, at `SKY_PROBE` of the resolve's table; its robust
//! mean over all directions). Capture-2 (street at sunset): 0.75 against a
//! probe of 1.64, 0.46; the cutscene: 0.094 against 50.4, 0.0019. So both
//! "out of doors" rules (sky in the view, the title's light) count only by
//! that share (from 0.02 to 0.06: `sky_lit` in the passes). In the cutscene
//! the eye's reflection is bounded to (0.22, 0.52, 1.34), its lit value
//! goes from (0.30, 0.37, 0.84) to (0.11, 0.10, 0.11), and the street at
//! sunset is as before (the replayer's `--reflect 1` and `1,2,0,1,0`). The
//! direction's own share of sky (the window) still keeps the title's value.
//! `0` or `off` (and the overlay's "Reflections: sky-lit test") gives the
//! rules as before; with no probe found in the table the test is left out.

use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::{HostList, host};

/// Programs of the title the stand-in follows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    /// Resolves the diffuse light.
    Resolve,
    /// Keeps the light visible surfaces send out.
    Radiance,
    /// Adds the lamps' light to what the air scatters (the last program
    /// that writes that volume before it is summed up along the view).
    Air,
    /// Resolves the reflections of smooth surfaces over time
    /// (`CS_TemporalResolve2_Opaque_*`, run indirectly): the stand-in for
    /// the reflections (`VICTORY_REFLECT_STANDIN`, below).
    Reflect,
}

/// The program's part in this, by its name in the container.
pub(crate) fn role(container: &[u8]) -> Option<Role> {
    let has = |name: &[u8]| container.windows(name.len()).any(|w| w == name);
    if has(b"CS_ScreenProbes_TemporalResolve") {
        Some(Role::Resolve)
    } else if has(b"CS_CacheScreenSpaceRadiance") {
        Some(Role::Radiance)
    } else if has(b"CS_AccumulateLocalLightInscatteringVolume") {
        Some(Role::Air)
    } else if has(b"CS_TemporalResolve2_Opaque") {
        Some(Role::Reflect)
    } else {
        None
    }
}

/// Where the resolve writes the diffuse light (R9G9B9E5 as 32-bit integers)
/// and reads the scene's depth, and where the other writes the light of
/// visible surfaces: root parameter and place in its table, in dwords.
pub(crate) const LIGHT: (u8, u32) = (1, 176);
/// (The depth plane's view: at (0, 464) the title has its stencil's, which
/// read as depth put every point at the far plane: no normals, creases or
/// places, until 2026-11-28.)
pub(crate) const DEPTH: (u8, u32) = (0, 688);
pub(crate) const RADIANCE: (u8, u32) = (1, 16);
/// Where the light the air scatters is.
pub(crate) const AIR: (u8, u32) = (1, 32);
/// Where the reflections' resolve writes them (R9G9B9E5 as 32-bit integers,
/// the picture's size; the same image twice, the second if the first is not
/// read) and where it reads the scene's depth (capture-2, list 218).
pub(crate) const REFLECTED: [(u8, u32); 2] = [(1, 128), (1, 144)];
pub(crate) const REFLECT_DEPTH: (u8, u32) = (0, 752);
/// Where the reflections' resolve has the title's sky probe (a cube,
/// R9G9B9E5; the program for the rays that miss, `CS_RayMiss`, reads it at
/// the same place of its table): capture-1 of D:, list 189, #3156.
pub(crate) const SKY_PROBE: (u8, u32) = (0, 832);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Set {
    Off,
    Estimate(f32),
    Constant(f32),
}

fn parse(set: &str) -> Set {
    let set = set.trim();
    let number = |t: &str| t.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
    match set.strip_prefix("constant:") {
        Some(level) => number(level).map_or(Set::Off, Set::Constant),
        None => number(set).map_or(Set::Off, Set::Estimate),
    }
}

fn set() -> Set {
    static SET: OnceLock<Set> = OnceLock::new();
    *SET.get_or_init(|| parse(&std::env::var("VICTORY_AMBIENT").unwrap_or_default()))
}

/// Whether the stand-in is on: set, and the title's rays find nothing.
pub(crate) fn on() -> bool {
    set() != Set::Off && !crate::pipeline::builder_runs()
}

/// The reflections' stand-in for the run's start
/// (`VICTORY_REFLECT_STANDIN`): the estimate's share, 0 off.
pub(crate) fn reflect_at_start() -> f32 {
    reflect_parse(std::env::var("VICTORY_REFLECT_STANDIN").ok().as_deref())
}

/// Unset: [`REFLECT_DEFAULT`]; `on`: 1; `off` or 0: off; a number: that share.
fn reflect_parse(set: Option<&str>) -> f32 {
    match set.map(str::trim) {
        None | Some("") => REFLECT_DEFAULT,
        Some("on") => 1.0,
        Some(v) => v.parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0),
    }
}

/// The reflections' stand-in when `VICTORY_REFLECT_STANDIN` is not set: on
/// (the user's runs with it at 1 looked right indoors; `0` or `off` turns
/// it off). It acts only while the title's own rays find nothing ([`on`]).
const REFLECT_DEFAULT: f32 = 1.0;

/// Whether the reflections' stand-in acts now: the estimate is on and the
/// menu's level is above 0.
fn reflect_level() -> f32 {
    if matches!(set(), Set::Estimate(_)) { crate::live::REFLECT_LEVEL.get().max(0.0) } else { 0.0 }
}

/// The stand-in's level for the run's start: the estimate's share or the
/// constant (0: off).
pub(crate) fn level_at_start() -> f32 {
    match set() {
        Set::Off => 0.0,
        Set::Estimate(level) | Set::Constant(level) => level,
    }
}

/// The stand-in's level and the creases' shade changed while playing: by
/// the overlay's menu (`crate::live::AMBIENT_*`), and by keys
/// (`VICTORY_AMBIENT_KEYS`, on; `0`: the menu only). While the title's
/// window has the focus and the menu is closed: F6 lowers the level by 0.1,
/// F7 raises it, F8 turns the creases' shade off and on, F9 puts back what
/// the run started with. Each change is logged ("ambient: ..."; "menu: ..."
/// from the menu). The level is the estimate's share (`VICTORY_AMBIENT=<n>`)
/// or the constant (`constant:<n>`); at 0 the title's own output is left
/// alone. Only with the stand-in on at the start (`VICTORY_AMBIENT` set).
mod live {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F6, VK_F7, VK_F8, VK_F9};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    use crate::live::{AMBIENT_LEVEL, AMBIENT_SHADED, AMBIENT_STRENGTH};

    /// When the keys were last looked at (ms), and which were down.
    static LOOKED: AtomicU64 = AtomicU64::new(0);
    static DOWN: [AtomicBool; 4] = [const { AtomicBool::new(false) }; 4];

    fn keys() -> bool {
        crate::toggled!("VICTORY_AMBIENT_KEYS")
    }

    /// The level to use now.
    pub(super) fn level() -> f32 {
        if keys() {
            poll();
        }
        AMBIENT_LEVEL.get()
    }

    /// The creases' shade strength to use now.
    pub(super) fn strength() -> f32 {
        if AMBIENT_SHADED.get() { AMBIENT_STRENGTH.get() } else { 0.0 }
    }

    /// Looks at the keys at most every 50 ms; a key acts when pressed.
    fn poll() {
        let now = crate::host::coarse_ms();
        let last = LOOKED.load(Relaxed);
        if now < last + 50 || LOOKED.compare_exchange(last, now, Relaxed, Relaxed).is_err() {
            return;
        }
        let mut process = 0;
        // SAFETY: plain queries; room for the answer.
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
        // (The menu has the keyboard while it is open.)
        let focused = process == std::process::id() && !crate::overlay::captured();
        for (i, key) in [VK_F6, VK_F7, VK_F8, VK_F9].into_iter().enumerate() {
            // SAFETY: a plain query.
            let down = unsafe { GetAsyncKeyState(i32::from(key)) } < 0;
            if DOWN[i].swap(down, Relaxed) || !down || !focused {
                continue;
            }
            let level = AMBIENT_LEVEL.get();
            match i {
                0 | 1 => {
                    let step = if i == 0 { -0.1 } else { 0.1 };
                    let to = ((level + step) * 10.0).round().clamp(0.0, 30.0) / 10.0;
                    AMBIENT_LEVEL.store(to);
                    tracing::info!(level = to, "ambient: the stand-in's level (F6 lower, F7 higher)");
                }
                2 => {
                    let shaded = !AMBIENT_SHADED.get();
                    AMBIENT_SHADED.store(shaded);
                    tracing::info!(creases_shaded = shaded, "ambient: the creases' shade (F8)");
                }
                _ => {
                    reset();
                    tracing::info!(level = AMBIENT_LEVEL.get(), "ambient: back to what the run started with (F9)");
                }
            }
        }
    }

    /// Everything back to what the run started with (F9, and the menu's
    /// button).
    pub(crate) fn reset() {
        use crate::live::{AMBIENT_AIR, AMBIENT_JUMP, AMBIENT_RADIUS, AMBIENT_SETTLE_MS};
        use crate::live::{REFLECT_LEAST, REFLECT_LEVEL, REFLECT_MOST, REFLECT_SKYLIT};
        AMBIENT_LEVEL.store(AMBIENT_LEVEL.start());
        AMBIENT_SHADED.store(AMBIENT_SHADED.start());
        REFLECT_SKYLIT.store(REFLECT_SKYLIT.start());
        for v in [
            &AMBIENT_STRENGTH,
            &AMBIENT_RADIUS,
            &AMBIENT_AIR,
            &AMBIENT_SETTLE_MS,
            &AMBIENT_JUMP,
            &REFLECT_LEVEL,
            &REFLECT_MOST,
            &REFLECT_LEAST,
        ] {
            v.store(v.start());
        }
    }
}

pub(crate) use live::reset;

/// The most the air scatters, as a multiple of the light around
/// (`VICTORY_AMBIENT_AIR=<multiple>`; unset or 0: what the title has; the
/// menu changes it).
fn air() -> f32 {
    crate::live::AMBIENT_AIR.get()
}

/// How the slow mean of the light around follows the frames
/// (`VICTORY_AMBIENT_SETTLE=<time constant in ms>[,<jump factor>[,<fresh
/// seconds>]]`; unset: 250,3; 0: 0.04 of the way a frame, as before, which is 25
/// frames: 0.8 s at the console's 30 frames a second, 2-4 s at 7-13). Set,
/// it is the same share of the way a second whatever the frame rate, and a
/// change by more than the jump factor (default 3; 0: none) is taken at
/// once. Rises (not jumps) take four times the time constant. Fresh seconds
/// (default 0: none): for that long after such a jump the light the title's
/// own resolve left is bounded by the estimate, not four times it, rising
/// back to four times by the end.
#[derive(Clone, Copy)]
struct Settle {
    ms: f32,
    jump: f32,
    fresh: f32,
}

fn settle() -> Option<Settle> {
    // The fresh seconds are read once; the time constant and the jump
    // factor are the menu's (`crate::live::AMBIENT_SETTLE_MS`, `_JUMP`,
    // which read the same variable at first).
    static FRESH: OnceLock<f32> = OnceLock::new();
    let fresh = *FRESH.get_or_init(|| {
        // Default on (250 ms, jump factor 3: reports/LIGHT-POPIN.md); `0`
        // gives the old 0.04 of the way a frame.
        let set = std::env::var("VICTORY_AMBIENT_SETTLE").unwrap_or_else(|_| "250,3".to_owned());
        let fresh = set.split(',').nth(2).and_then(|p| p.trim().parse::<f32>().ok());
        let fresh = fresh.filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(0.0);
        tracing::info!(
            ms = crate::live::AMBIENT_SETTLE_MS.get(),
            jump = crate::live::AMBIENT_JUMP.get(),
            fresh,
            "the stand-in's mean of the light around settles by the clock (VICTORY_AMBIENT_SETTLE; 0 ms: by the frame)"
        );
        fresh
    });
    let ms = crate::live::AMBIENT_SETTLE_MS.get();
    let jump = crate::live::AMBIENT_JUMP.get().max(0.0);
    (ms > 0.0).then_some(Settle { ms, jump, fresh })
}

/// The share of the way the slow mean goes at this frame's keeping
/// ([`Role::Radiance`]; the other passes do not read it).
fn follow(role: Role) -> f32 {
    match settle() {
        Some(settle) if role == Role::Radiance => 1.0 - (-frame_ms(role) / settle.ms).exp(),
        _ => 0.04,
    }
}

/// Milliseconds since the last keeping ([`Role::Radiance`], once a frame);
/// the first, and after a pause of over a second, as a frame of 30. Other
/// roles: the last answer.
fn frame_ms(role: Role) -> f32 {
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
    static LAST: AtomicU64 = AtomicU64::new(0);
    static DT: AtomicU32 = AtomicU32::new(0x4204_0000); // 33.0
    if role != Role::Radiance {
        return f32::from_bits(DT.load(Relaxed));
    }
    // (Asked twice in a keeping: the words and the share.)
    static ASKED: AtomicU64 = AtomicU64::new(0);
    let now = crate::host::now_ms();
    if ASKED.swap(now, Relaxed) == now {
        return f32::from_bits(DT.load(Relaxed));
    }
    let last = LAST.swap(now, Relaxed);
    let dt = match now.saturating_sub(last) {
        0 => 1.0,
        dt if last == 0 || dt > 1000 => 33.0,
        dt => dt as f32,
    };
    DT.store(dt.to_bits(), Relaxed);
    dt
}

/// Strength (0 with the shade off) and radius of the creases' shade, as the
/// menu and the keys have them (`VICTORY_AMBIENT_SHADE` at first).
fn shade() -> [f32; 2] {
    [live::strength(), crate::live::AMBIENT_RADIUS.get().max(0.01)]
}

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=15, b0), DescriptorTable(SRV(t0)), DescriptorTable(UAV(u0)), UAV(u1), UAV(u2), UAV(u3), UAV(u4), DescriptorTable(SRV(t1)), StaticSampler(s0, filter = FILTER_MIN_MAG_MIP_LINEAR)"
#define CX 64
#define CY 36
#define CELLS (CX * CY)
#define PX 160
#define PY 90
#define BANDS 8
// Where in `stats` the title's own light is tallied, in how many octaves,
// and where its median is.
#define TALLY 64
#define BINS 32
#define TITLE_AT 192
// Where in `stats` the scale of the cells as they are now to the slow mean
// is (`mean`, `gather`).
#define SCALE_AT 200
// The title's own light against the screen's from which on it is out of
// doors, and from which on altogether (outdoors 1.40 by day, capture-3, and
// 0.40 at night, capture-1; indoors it leaves black).
#define OUT_FROM 0.1
#define OUT_TO 0.25
// Where in `stats` the light of the title's sky probe is (`sky_share`: its
// robust mean as RGB, and 1 when it was read), and the title's own light
// against it from which on that light is the sky's, and from which on
// altogether (`sky_lit`).
#define PROBE_AT 208
#define PROBE_N 256
#define LIT_FROM 0.02
#define LIT_TO 0.06
cbuffer Set : register(b0) {
    float level; float constant; float strength; float radius;
    float near; float tan_y; uint width; uint height;
    float follow; float most; float air; uint probe;
    float jump; float fresh; float dt;
};
// (The reflections' passes have no use for `fresh`: there it is 1 when the
// sky probe is read and the sky-lit test is on, `VICTORY_REFLECT_SKYLIT`.)
Texture2D<float> depth : register(t0);
// Cells: the light they send out (then, at CELLS, the slow mean), from
// CELLS + 1 on where they are.
RWStructuredBuffer<float4> cells : register(u1);
// Three a point: red, green and blue, each a mean and a direction.
RWStructuredBuffer<float4> points : register(u2);
// For the light probe (`crate::lightprobe`): sampled pixels, and the sums of
// what the title's resolve left, what was found and what was written (bytes
// 0 to 15); the title's own light (TALLY, TITLE_AT).
RWByteAddressBuffer stats : register(u3);
// A point: the share of its surroundings that is sky (cells at the far
// plane), a mean and a direction.
RWStructuredBuffer<float4> sky : register(u4);
static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);

// The title's own light this frame: the median of what its resolve left on
// the surfaces seen (0 indoors, where it leaves black; out of doors the
// sky's light, whichever way the camera looks).
float title_light() {
    return asfloat(stats.Load(TITLE_AT));
}

// Out of doors, as a share: the title's own light is a fair part of the
// light the screen shows (the slow mean of the cells), not the black it
// leaves indoors.
float outdoors() {
    float shown = max(dot(cells[CELLS].rgb, LUMA), 1e-6);
    return smoothstep(OUT_FROM, OUT_TO, title_light() / shown);
}

// The title's own light is the sky's, as a share: a fair part of the light
// its sky probe gives (what every ray that misses returns, scaled), as out
// of doors, where its probes' rays that miss see the sky (0.46 at sunset,
// capture-2). Indoors its resolve leaves black, or only what its screen
// traces find of the room and its lamps: 0.0019 in the cutscene of
// capture-1 (D:), whose room counted as out of doors by `outdoors()` and
// kept the sky in its reflections (glowing blue eyes). 1 when the probe was
// not read (the test off, or no probe found in the resolve's table).
float sky_lit() {
    float4 sky_probe = asfloat(stats.Load4(PROBE_AT));
    if (sky_probe.w <= 0.0) return 1.0;
    return smoothstep(LIT_FROM, LIT_TO, title_light() / max(dot(sky_probe.rgb, LUMA), 1e-6));
}

// The garbage of the probes' memory on AMD: magenta.
bool garbage(float3 c) {
    return c.g < 0.5 * min(c.r, c.b) && max(c.r, c.b) > 0.02;
}

// The octave of a brightness among BINS (0: black, below 2^-16).
uint octave(float l) {
    return l < exp2(-16.0) ? 0 : uint(clamp(floor(log2(l)) + 17.0, 1.0, BINS - 1.0));
}

// The brightness below which that share of what was tallied by octaves
// is, within the octave by the share below it (the lowest is black).
float quantile(uint bins[BINS], float share) {
    uint all = 0;
    for (uint i = 0; i < BINS; i++) all += bins[i];
    float middle = float(all) * share, before = 0.0;
    for (uint j = 0; j < BINS; j++) {
        float n = float(bins[j]);
        if (n > 0.0 && before + n >= middle) {
            return j == 0 ? 0.0 : exp2(float(j) - 17.0 + saturate((middle - before) / n));
        }
        before += n;
    }
    return 0.0;
}

// The point seen at a texel, in metres from the eye (x right, y up, z away).
float3 seen(int2 p, float2 size) {
    float d = depth.Load(int3(clamp(p, int2(0, 0), int2(size) - 1), 0));
    float z = min(near / max(d, 1e-7), 1000.0);
    float2 ndc = (float2(p) + 0.5) / size * 2.0 - 1.0;
    return float3(ndc.x * tan_y * size.x / size.y * z, -ndc.y * tan_y * z, z);
}

// The surface's normal at a texel, towards the eye, from the depth around;
// `c` the point seen there.
float3 normal_at(int2 p, float2 size, out float3 c) {
    c = seen(p, size);
    float3 l = seen(p + int2(-1, 0), size), r = seen(p + int2(1, 0), size);
    float3 u = seen(p + int2(0, -1), size), d = seen(p + int2(0, 1), size);
    float3 dx = abs(l.z - c.z) < abs(r.z - c.z) ? c - l : r - c;
    float3 dy = abs(u.z - c.z) < abs(d.z - c.z) ? c - u : d - c;
    float3 n = normalize(cross(dy, dx) + float3(0, 0, -1e-9));
    if (dot(n, c) > 0.0) n = -n;
    return n;
}

// A little noise of a texel's place, 0 to 1.
float noise_at(int2 p) {
    return frac(52.9829189 * frac(dot(float2(p), float2(0.06711056, 0.00583715))));
}

// The four points around a texel (of the 160x90) and their weights, those
// at its own depth `z` first; which four is dithered a little.
void around(int2 p, float2 size, float z, float noise, out uint q[4], out float w[4]) {
    float2 g = (float2(p) + 0.5) / size * float2(PX, PY) - 0.5 + (noise - 0.5) * 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    for (int k = 0; k < 4; k++) {
        int2 at = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float there = seen(int2((float2(at) + 0.5) * size / float2(PX, PY)), size).z;
        float2 b = float2(k & 1 ? f.x : 1 - f.x, k >> 1 ? f.y : 1 - f.y);
        w[k] = (b.x * b.y + 1e-3) / (0.02 + abs(there - z) / z);
        q[k] = uint(at.y * PX + at.x);
    }
}

float3 unpack(uint v) {
    return float3(v & 511, (v >> 9) & 511, (v >> 18) & 511) * exp2(float(v >> 27) - 24.0);
}
uint pack(float3 c) {
    c = clamp(c, 0.0, 65408.0);
    float top = max(c.r, max(c.g, c.b));
    int e = clamp(int(floor(log2(max(top, 1e-9)))) + 16, 0, 31);
    float scale = exp2(float(24 - e));
    if (top * scale >= 511.5) { e = min(e + 1, 31); scale = exp2(float(24 - e)); }
    uint3 m = min(uint3(c * scale + 0.5), 511u);
    return m.r | (m.g << 9) | (m.b << 18) | (uint(e) << 27);
}

#ifdef KEEP
RWTexture2D<float3> radiance : register(u0);
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void keep(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    radiance.GetDimensions(w, h);
    float3 sum = 0;
    for (uint y = 0; y < 5; y++) for (uint x = 0; x < 5; x++) {
        uint2 p = uint2((float2(at.xy) + (float2(x, y) + 0.5) / 5.0) * float2(w, h) / float2(CX, CY));
        float3 c = max(radiance[p], 0.0);
        c = any(isnan(c)) || any(isinf(c)) ? 0.0 : c;
        // Lamps and glints count, but not for everything.
        sum += c / max(1.0, dot(c, LUMA) / 20.0);
    }
    float3 cell = sum / 25.0;
    // (constant below 0, never so in a run: a bright region of that light,
    // 24 cells right of the middle (1 % of the screen), as a sign coming
    // into view, for the frame replayer's comparisons.)
    if (constant < 0.0 && at.x >= 40 && at.x < 46 && at.y >= 14 && at.y < 18) cell += -constant;
    cells[at.y * CX + at.x] = float4(cell, 1.0);
}
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void mean() {
    // A few bright cells (a sign, a lamp, a lit window coming into view)
    // do not lift the light everywhere: no cell counts for more than the
    // tenth brightest of them or four times the middle one, whichever is
    // more; what it has above that it keeps for its surroundings alone
    // (`gather`), as the share above it in its fourth part. (strength below
    // 0, never so in a run: the rule before, for the replayer's
    // comparisons.)
    bool robust = strength >= 0.0;
    uint bins[BINS];
    for (uint o = 0; o < BINS; o++) bins[o] = 0;
    for (uint i = 0; i < CELLS; i++) bins[octave(dot(cells[i].rgb, LUMA))] += 1;
    float cap = robust ? max(max(quantile(bins, 0.9), 4.0 * quantile(bins, 0.5)), 1e-6) : 3.4e38;
    float3 sum = 0;
    for (uint j = 0; j < CELLS; j++) {
        float3 c = cells[j].rgb;
        float l = dot(c, LUMA);
        float k = l > cap ? cap / l : 1.0;
        cells[j] = float4(c * k, 1.0 / k);
        sum += c * k;
    }
    float4 was = cells[CELLS];
    float3 now = sum / CELLS;
    // (`jump` > 0: a change of more than that factor either way is
    // followed at once, as a new room is.)
    float a = max(dot(now, LUMA), 1e-5), b = max(dot(was.rgb, LUMA), 1e-5);
    bool jumped = jump > 0.0 && max(a / b, b / a) > jump;
    // Rises are followed four times slower than falls: lights coming into
    // view do not pump the scene.
    float share = robust && a > b ? 1.0 - pow(1.0 - follow, 0.25) : follow;
    // Its fourth part: seconds since the light around last jumped (from
    // 0.001; 0: nothing kept yet).
    float age = was.a > 0.0 && !jumped ? was.a + dt : 0.001;
    float3 slow = was.a > 0.0 ? lerp(was.rgb, now, jumped ? 1.0 : share) : now;
    cells[CELLS] = float4(slow, age);
    // The cells as they are now, brighter than the slow mean, are scaled
    // down to it (`gather`): the light rises as the slow mean does, and
    // falls at once.
    stats.Store(SCALE_AT, asuint(robust ? min(1.0, max(dot(slow, LUMA), 1e-9) / a) : 1.0));
}
#endif

#ifdef PLACE
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void place(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(CX, CY)), size);
    cells[CELLS + 1 + at.y * CX + at.x] = float4(p, p.z * p.z);
}
#endif

#ifdef GATHER
[RootSignature(RS)]
[numthreads(8, 2, 1)]
void gather(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(PX, PY)), size);
    float r2 = 0.25 + 0.0025 * p.z * p.z;
    float whole = 0;
    float3 toward = 0, light = 0, red = 0, green = 0, blue = 0;
    for (uint i = 0; i < CELLS; i++) {
        float4 c = cells[CELLS + 1 + i];
        float4 cell = cells[i];
        float3 d = c.xyz - p;
        float dd = dot(d, d);
        // What a bright cell has above the others' (`mean`) lights only
        // what is near it.
        float3 L = cell.rgb * (1.0 + max(cell.a - 1.0, 0.0) * r2 / (dd + r2));
        float w = c.w / (dd + r2);
        float3 dir = d / sqrt(dd + 0.25 * r2);
        whole += w;
        toward += w * dir;
        light += w * L;
        red += w * L.r * dir;
        green += w * L.g * dir;
        blue += w * L.b * dir;
    }
    // Scaled to the slow mean while the light rises (`mean`; 0: not yet
    // written).
    float scale = asfloat(stats.Load(SCALE_AT));
    scale = scale > 0.0 && scale <= 1.0 ? scale : 1.0;
    whole = max(whole, 1e-6);
    toward /= whole;
    whole /= scale;
    light /= whole;
    uint at0 = (at.y * PX + at.x) * 3;
    points[at0] = float4(red / whole - light.r * toward, light.r);
    points[at0 + 1] = float4(green / whole - light.g * toward, light.g);
    points[at0 + 2] = float4(blue / whole - light.b * toward, light.b);
}
#endif

#ifdef TITLE
// The title's own light: what its resolve left, tallied by octaves of
// brightness at four places around each of the 160x90 points (not the sky,
// not the garbage), in `stats` from TALLY; then its median at TITLE_AT, with
// how many places were tallied, and the tally cleared for the next frame.
RWTexture2D<uint> light : register(u0);
[RootSignature(RS)]
[numthreads(8, 2, 1)]
void tally(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float2 cell = size / float2(PX, PY);
    for (uint k = 0; k < 4; k++) {
        int2 p = int2((float2(at.xy) + float2(k & 1, k >> 1) * 0.5 + 0.25) * cell);
        if (seen(p, size).z > 900.0) continue;
        float3 c = unpack(light[p]);
        if (garbage(c)) continue;
        uint ignored;
        stats.InterlockedAdd(TALLY + 4 * octave(dot(c, LUMA)), 1, ignored);
    }
}
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void typical() {
    uint bins[BINS];
    uint all = 0;
    for (uint i = 0; i < BINS; i++) {
        bins[i] = stats.Load(TALLY + 4 * i);
        all += bins[i];
    }
    // (Fewer than 64 places: the view is sky, or nothing is known.)
    float t = all >= 64 ? quantile(bins, 0.5) : 0.0;
    stats.Store2(TITLE_AT, uint2(asuint(t), all));
    for (uint k = 0; k < BINS; k++) stats.Store(TALLY + 4 * k, 0);
}
#endif

#ifdef AIR
RWTexture3D<float3> scattered : register(u0);
// No more than a multiple of the light around: of the room as the last
// seconds showed it, and of the surface seen in this direction (towards a
// window the air outside may be as bright as the sky is).
[RootSignature(RS)]
[numthreads(8, 8, 2)]
void clear_air(uint3 at : SV_DispatchThreadID) {
    uint w, h, d;
    scattered.GetDimensions(w, h, d);
    if (at.x >= w || at.y >= h || at.z >= d) return;
    uint2 q = min(uint2((float2(at.xy) + 0.5) / float2(w, h) * float2(PX, PY)), uint2(PX - 1, PY - 1));
    uint at0 = (q.y * PX + q.x) * 3;
    float3 seen_there = float3(points[at0].w, points[at0 + 1].w, points[at0 + 2].w);
    float far = float(at.z) / float(d);
    // (Nor less than a multiple of the title's own light: out of doors the
    // sky's, which the screen may not show.)
    float cap = air * max(lerp(dot(cells[CELLS].rgb, LUMA), dot(seen_there, LUMA), far), title_light());
    float3 c = scattered[at];
    float has = dot(c, LUMA);
    if (has > cap) scattered[at] = c * (cap / has);
}
#endif

#ifdef RAISE
RWTexture2D<uint> light : register(u0);
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void raise(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    if (at.x >= width || at.y >= height) return;
    int2 p = int2(at.xy);
    float3 c;
    float3 n = normal_at(p, size, c);
    // How open it is (as in beloooo's cd9f78ce).
    float open = 1.0;
    float px = min(radius * size.y / (2.0 * tan_y * c.z), 128.0);
    float noise = noise_at(p);
    if (strength > 0.0 && px >= 1.5 && c.z < 400.0) {
        float sum = 0.0;
        const int N = 12;
        for (int i = 0; i < N; i++) {
            float a = i * 2.399963 + noise * 6.2831853;
            float2 o = float2(cos(a), sin(a)) * (sqrt((i + 0.5) / N) * px);
            float3 v = seen(p + int2(round(o)), size) - c;
            float vv = dot(v, v);
            float over = dot(v, n) - 0.004 * c.z - 0.005;
            sum += max(over, 0.0) / sqrt(vv + 1e-6) * saturate(1.0 - vv / (radius * radius));
        }
        open = saturate(1.0 - strength * 2.0 * sum / N);
    }
    float3 found;
    if (constant > 0.0) {
        found = float3(1.0, 0.98, 0.94) * constant * open;
        light[p] = pack(found);
        return;
    }
    // Between the four points around, those at its own depth first.
    uint q[4];
    float w[4];
    around(p, size, c.z, noise, q, w);
    float4 sr = 0, sg = 0, sb = 0;
    float sum = 0;
    for (int k = 0; k < 4; k++) {
        uint at0 = q[k] * 3;
        sr += w[k] * points[at0];
        sg += w[k] * points[at0 + 1];
        sb += w[k] * points[at0 + 2];
        sum += w[k];
    }
    float3 all = float3(sr.w, sg.w, sb.w) / sum;
    found = all + 1.2 * float3(dot(sr.xyz, n), dot(sg.xyz, n), dot(sb.xyz, n)) / sum;
    found = clamp(found, 0.2 * all, 2.5 * all);
    found = lerp(found, cells[CELLS].rgb, 0.2) * level * open;
    float3 was = unpack(light[p]);
    // Filter magenta garbage probes left by uninitialized/corrupted memory on AMD.
    if (garbage(was)) was = 0.0;
    float left = dot(was, LUMA);
    float has = left;
    float estimate = max(dot(found, LUMA), 1e-6);
    // The title's own light this frame (its median), counted for as much as
    // it can be true: for `fresh` seconds after the light around jumped (a
    // new room) not at all at first, as its history holds the place before.
    float ramp = fresh > 0.0 ? saturate(cells[CELLS].a / fresh) : 1.0;
    float typical = title_light() * ramp;
    // What the program left counts up to `most` times the estimate or the
    // title's own typical light, whichever is more: only what stands out of
    // both is the blocks of other memory. Out of doors its light is the
    // sky's whichever way the camera looks; the estimate is only what the
    // screen shows (dark asphalt when looking down), so it alone does not
    // bound it.
    float top = max(estimate * lerp(1.0, most, ramp), typical * most);
    was *= min(1.0, top / max(has, 1e-6));
    // Raised only where the title's light is missing: by the share of the
    // estimate its typical light does not give (all of it indoors, where it
    // leaves black), and at pixels far below its typical light (blocks it
    // left black).
    float lack = saturate(1.0 - typical / estimate);
    float hole = typical > 0.0 ? 1.0 - smoothstep(0.05, 0.25, has / typical) : 1.0;
    float3 written = max(was, found * max(lack, hole));
    light[p] = pack(written);
    if (probe != 0 && (at.x & 15) == 0 && (at.y & 15) == 0) {
        uint ignored;
        stats.InterlockedAdd(0, 1, ignored);
        stats.InterlockedAdd(4, uint(min(left, 1000.0) * 256.0), ignored);
        stats.InterlockedAdd(8, uint(min(dot(found, LUMA), 1000.0) * 256.0), ignored);
        stats.InterlockedAdd(12, uint(min(dot(written, LUMA), 1000.0) * 256.0), ignored);
    }
}
#endif

#ifdef SKY
// The title's sky probe (R9G9B9E5 cube): what its program for the rays that
// miss (`CS_RayMiss`) returns, more or less.
TextureCube<float3> sky_probe : register(t1);
SamplerState smooth : register(s0);

// Directions spread evenly over the sphere (a Fibonacci spiral).
float3 probe_dir(uint i) {
    float z = 1.0 - (float(i) + 0.5) * (2.0 / PROBE_N);
    float r = sqrt(saturate(1.0 - z * z));
    float a = float(i) * 2.399963;
    return float3(r * cos(a), z, r * sin(a));
}
float3 probe_at(uint i) {
    float3 c = max(sky_probe.SampleLevel(smooth, probe_dir(i), 0.0), 0.0);
    return any(isnan(c)) || any(isinf(c)) ? 0.0 : c;
}

// At the 160x90 points, as `gather` weighs the cells: the share of them
// that is sky (seen at the far plane), as a mean and a direction.
[RootSignature(RS)]
[numthreads(8, 2, 1)]
void sky_share(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(PX, PY)), size);
    float r2 = 0.25 + 0.0025 * p.z * p.z;
    float whole = 0, share = 0;
    float3 toward = 0, open = 0;
    for (uint i = 0; i < CELLS; i++) {
        float4 c = cells[CELLS + 1 + i];
        float3 d = c.xyz - p;
        float dd = dot(d, d);
        float w = c.w / (dd + r2);
        float3 dir = d / sqrt(dd + 0.25 * r2);
        float s = c.z > 900.0 ? w : 0.0;
        whole += w;
        toward += w * dir;
        share += s;
        open += s * dir;
    }
    whole = max(whole, 1e-6);
    share /= whole;
    sky[at.y * PX + at.x] = float4(open / whole - share * toward / whole, share);
    // Eight bands of height of the whole view (by the cells' directions
    // from the eye, between the lowest and the highest): the share of each
    // that is sky; for directions the screen does not show.
    uint band = at.y * PX + at.x;
    if (band < BANDS) {
        float low = 1.0, high = -1.0;
        for (uint i = 0; i < CELLS; i++) {
            float y = normalize(cells[CELLS + 1 + i].xyz + float3(0, 0, 1e-6)).y;
            low = min(low, y);
            high = max(high, y);
        }
        float tall = max(high - low, 1e-4) / BANDS;
        float counted = 0, clear = 0;
        for (uint j = 0; j < CELLS; j++) {
            float4 c = cells[CELLS + 1 + j];
            float y = normalize(c.xyz + float3(0, 0, 1e-6)).y;
            if (min(uint((y - low) / tall), BANDS - 1) == band) {
                counted += 1.0;
                clear += c.z > 900.0 ? 1.0 : 0.0;
            }
        }
        sky[PX * PY + band] = float4(counted > 0.0 ? clear / counted : -1.0, counted, low, high);
    }
    // The light of the sky probe over all directions (`sky_lit`): a mean of
    // PROBE_N samples, none counting for more than eight times their median
    // (the sun's disc, if the probe has it, does not make the sky bright).
    if (band == BANDS) {
        float4 found = 0;
        if (fresh > 0.0) {
            uint bins[BINS];
            for (uint o = 0; o < BINS; o++) bins[o] = 0;
            for (uint i = 0; i < PROBE_N; i++) bins[octave(dot(probe_at(i), LUMA))] += 1;
            float top = 8.0 * max(quantile(bins, 0.5), 1e-6);
            float3 sum = 0;
            for (uint j = 0; j < PROBE_N; j++) {
                float3 c = probe_at(j);
                float l = dot(c, LUMA);
                sum += l > top ? c * (top / l) : c;
            }
            found = float4(sum / PROBE_N, 1.0);
        }
        stats.Store4(PROBE_AT, asuint(found));
    }
}
#endif

#ifdef MIRROR
// The reflections the title resolved: what a pixel reflects is no more
// than `most` times the light the estimate has for the reflected direction,
// except where the sky is seen that way; `air` (`least`) times it at least.
RWTexture2D<uint> light : register(u0);
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void mirror(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    if (at.x >= width || at.y >= height) return;
    int2 p = int2(at.xy);
    float3 c;
    float3 n = normal_at(p, size, c);
    // The sky itself.
    if (c.z > 900.0) return;
    float3 r = reflect(normalize(c), n);
    uint q[4];
    float w[4];
    around(p, size, c.z, noise_at(p), q, w);
    float4 sr = 0, sg = 0, sb = 0, so = 0;
    float sum = 0;
    for (int k = 0; k < 4; k++) {
        uint at0 = q[k] * 3;
        sr += w[k] * points[at0];
        sg += w[k] * points[at0 + 1];
        sb += w[k] * points[at0 + 2];
        so += w[k] * sky[q[k]];
        sum += w[k];
    }
    float3 all = float3(sr.w, sg.w, sb.w) / sum;
    float3 found = all + 1.5 * float3(dot(sr.xyz, r), dot(sg.xyz, r), dot(sb.xyz, r)) / sum;
    found = clamp(found, 0.1 * all, 3.0 * all) * level;
    // Where the sky is seen that way: by the points around for directions
    // into the picture, by the view's bands of height for those back
    // towards the eye (which the screen does not show).
    float near_open = saturate(so.w / sum + 2.0 * dot(so.xyz, r) / sum);
    float4 lowest = sky[PX * PY];
    float b = saturate((r.y - lowest.z) / max(lowest.w - lowest.z, 1e-4)) * BANDS - 0.5;
    uint b0 = uint(clamp(floor(b), 0.0, BANDS - 1.0)), b1 = min(b0 + 1, BANDS - 1);
    float s0 = sky[PX * PY + b0].x, s1 = sky[PX * PY + b1].x;
    s0 = s0 < 0.0 ? max(s1, 0.0) : s0;
    s1 = s1 < 0.0 ? s0 : s1;
    float far_open = lerp(s0, s1, saturate(b - float(b0)));
    float open = lerp(far_open, near_open, saturate(r.z * 2.0));
    // Out of doors (sky in more than a few hundredths of the view) the
    // title's own stays: its sky probe is what is seen there more or less,
    // and what lies behind the eye is not known. Indoors (no sky, or a
    // little through windows) the bound holds.
    float clear = 0, counted = 0;
    for (uint k = 0; k < BANDS; k++) {
        float4 band = sky[PX * PY + k];
        clear += max(band.x, 0.0) * band.y;
        counted += band.y;
    }
    // (constant below 0: not so, for the frame replayer's comparisons: as
    // when looking down at the road, no sky in the view.)
    // Either only where the title's own light is the sky's (`sky_lit`): a
    // room with a window that shows sky, or whose lamps its screen traces
    // find, is not out of doors.
    float lit = sky_lit();
    if (constant >= 0.0) open = max(open, lit * smoothstep(0.03, 0.15, clear / max(counted, 1.0)));
    // Out of doors by the title's own light too, which does not go when the
    // sky leaves the view (constant -2: not so either, to see what the bound
    // does indoors).
    if (constant > -1.5) open = max(open, lit * outdoors());
    float3 was = unpack(light[p]);
    float has = dot(was, LUMA);
    // No less than `most` times the title's own typical light either.
    float cap = most * max(dot(found, LUMA), title_light());
    float top = lerp(cap, max(has, cap), open);
    if (has > top) was *= top / max(has, 1e-6);
    if (air > 0.0) was = max(was, air * found);
    light[p] = pack(was);
}
#endif
"#;

/// Bytes of the cells' buffer and of the points'.
const CELLS: u64 = 64 * 36;
const CELL_BYTES: u64 = (2 * CELLS + 1) * 16;
const POINT_BYTES: u64 = 160 * 90 * 48;
/// Bytes of the points' sky shares.
pub(crate) const SKY_BYTES: u64 = (160 * 90 + 8) * 16;
/// Where the slow mean is among the cells (float4s).
pub(crate) const CELLS_AT: u32 = CELLS as u32;

struct Pass {
    root: ID3D12RootSignature,
    keep: ID3D12PipelineState,
    mean: ID3D12PipelineState,
    place: ID3D12PipelineState,
    gather: ID3D12PipelineState,
    tally: ID3D12PipelineState,
    typical: ID3D12PipelineState,
    raise: ID3D12PipelineState,
    air: ID3D12PipelineState,
    sky: ID3D12PipelineState,
    mirror: ID3D12PipelineState,
    cells: ID3D12Resource,
    points: ID3D12Resource,
    stats: ID3D12Resource,
    skies: ID3D12Resource,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

/// The root signature of the passes and those of `parts` (the part's
/// definition and entry point).
fn pipelines<const N: usize>(
    device: &ID3D12Device,
    parts: [(&str, windows::core::PCSTR); N],
) -> windows::core::Result<(ID3D12RootSignature, [ID3D12PipelineState; N])> {
    let mut root: Option<ID3D12RootSignature> = None;
    let mut made = Vec::with_capacity(N);
    for (part, entry) in parts {
        let code = crate::host::compile(&format!("#define {part}\n{SOURCE}"), entry, s!("cs_5_1"))?;
        // SAFETY: the root signature is inside the shader; plain creations.
        unsafe {
            if root.is_none() {
                root = Some(device.CreateRootSignature(0, &code)?);
            }
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            made.push(device.CreateComputePipelineState(&desc)?);
        }
    }
    let root = root.ok_or_else(windows::core::Error::empty)?;
    let made: [ID3D12PipelineState; N] = made.try_into().map_err(|_| windows::core::Error::empty())?;
    Ok((root, made))
}

/// The reflections' passes alone (for the frame replayer's `--reflect`):
/// the root signature, the sky shares' pass (dispatched 20x45) and the
/// bound (8x8 pixels a group). Root constants as [`after`] sets them for
/// [`Role::Reflect`]; tables of the depth and the reflections; the cells,
/// the points, the probe's sums and the sky shares as root views.
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
pub(crate) fn reflect_pipelines(
    device: &ID3D12Device,
) -> windows::core::Result<(ID3D12RootSignature, ID3D12PipelineState, ID3D12PipelineState)> {
    let (root, [sky, mirror]) = pipelines(device, [("SKY", s!("sky_share")), ("MIRROR", s!("mirror"))])?;
    Ok((root, sky, mirror))
}

/// The diffuse light's passes as a run has them (for the frame replayer's
/// `--ambient`): the root signature; after the light of visible surfaces is
/// kept ([`Role::Radiance`]) the cells (dispatched 8x9) and their mean
/// (1x1); after the resolve ([`Role::Resolve`]) the cells' places (8x9), the
/// points (20x45), the tally of the title's own light (20x45), its median
/// (1x1) and the raise (8x8 pixels a group). Bound as [`after`] binds them.
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
pub(crate) fn ambient_pipelines(
    device: &ID3D12Device,
) -> windows::core::Result<(ID3D12RootSignature, [ID3D12PipelineState; 7])> {
    pipelines(device, [
        ("KEEP", s!("keep")),
        ("KEEP", s!("mean")),
        ("PLACE", s!("place")),
        ("GATHER", s!("gather")),
        ("TITLE", s!("tally")),
        ("TITLE", s!("typical")),
        ("RAISE", s!("raise")),
    ])
}

/// Where the title's own light (its median, `f32`) and the number of places
/// it was taken from (`u32`) are in the probe's sums: the replayer's report.
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
pub(crate) const TITLE_AT: usize = 192;
/// Where the scale of the cells as they are now to the slow mean is (`f32`;
/// below 1 while the light rises).
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
pub(crate) const SCALE_AT: usize = 200;
/// Where the light of the title's sky probe is (`f32` red, green, blue, and
/// 1 when it was read): the replayer's report.
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
pub(crate) const PROBE_AT: usize = 208;

/// The root constants of the reflections' passes: the estimate's share,
/// the most and the least, for a picture of that size.
#[cfg(test)]
pub(crate) fn reflect_words(level: f32, most: f32, least: f32, size: [u32; 2]) -> [u32; 15] {
    reflect_words_gated(level, most, least, size, 1.0, true)
}

/// The same, and what says the view is out of doors, where the title's
/// reflections stay: above 0 (always so in a run) sky in the view or the
/// title's own light; 0 only the title's own light (as when looking down at
/// the road); below 0 nothing (what the bound does indoors). `skylit`: either
/// counts only where the title's own light is the sky's (`sky_lit` in the
/// passes; the sky probe must be bound at root parameter 7).
pub(crate) fn reflect_words_gated(
    level: f32,
    most: f32,
    least: f32,
    size: [u32; 2],
    outdoors: f32,
    skylit: bool,
) -> [u32; 15] {
    let mut words = [0u32; 15];
    let gate = if outdoors > 0.0 {
        0.0
    } else if outdoors == 0.0 {
        -1.0
    } else {
        -2.0
    };
    for (to, v) in words.iter_mut().zip([level, gate, 0.0, 1.0, 0.1, 0.45]) {
        *to = v.to_bits();
    }
    words[6] = size[0];
    words[7] = size[1];
    words[9] = most.to_bits();
    words[10] = least.to_bits();
    words[13] = if skylit { 1.0f32 } else { 0.0 }.to_bits();
    words
}

fn make(device: &ID3D12Device, buffer: impl Fn(u64) -> Option<ID3D12Resource>) -> windows::core::Result<Pass> {
    let (root, [keep, mean, place, gather, tally, typical, raise, air, sky, mirror]) = pipelines(device, [
        ("KEEP", s!("keep")),
        ("KEEP", s!("mean")),
        ("PLACE", s!("place")),
        ("GATHER", s!("gather")),
        ("TITLE", s!("tally")),
        ("TITLE", s!("typical")),
        ("RAISE", s!("raise")),
        ("AIR", s!("clear_air")),
        ("SKY", s!("sky_share")),
        ("MIRROR", s!("mirror")),
    ])?;
    let made = |bytes| buffer(bytes).ok_or_else(windows::core::Error::empty);
    Ok(Pass {
        root,
        keep,
        mean,
        place,
        gather,
        tally,
        typical,
        raise,
        air,
        sky,
        mirror,
        cells: made(CELL_BYTES)?,
        points: made(POINT_BYTES)?,
        stats: made(256)?,
        skies: made(SKY_BYTES)?,
    })
}

fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let host = host()?;
        make(&host.device, |bytes| host.uav_buffer(bytes))
            .inspect_err(|e| tracing::warn!(error = %e, "no stand-in for the indirect light"))
            .ok()
    })
    .as_ref()
}

/// The probe's sums and the cells (with the slow mean), once the passes are
/// made and the stand-in is on.
pub(crate) fn probe_buffers() -> Option<(ID3D12Resource, ID3D12Resource)> {
    if !on() {
        return None;
    }
    pass().map(|p| (p.stats.clone(), p.cells.clone()))
}

fn uav_barrier(list: &ID3D12GraphicsCommandList) {
    let barrier = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
    // SAFETY: an open list; the barrier names no resource.
    unsafe { list.ResourceBarrier(&[barrier]) };
}

/// Whether the light of a frame has been kept: the estimate has something
/// to begin with.
static KEPT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What the passes read and write, as views in the heap the list has set.
pub(crate) struct Views {
    /// The image the title's program just wrote.
    pub(crate) image: D3D12_GPU_DESCRIPTOR_HANDLE,
    /// The scene's depth, for [`Role::Resolve`].
    pub(crate) depth: D3D12_GPU_DESCRIPTOR_HANDLE,
    /// The size of the image, and how many slices it has.
    pub(crate) size: [u32; 2],
    pub(crate) slices: u32,
    /// The title's sky probe, for [`Role::Reflect`] (the sky-lit test,
    /// `VICTORY_REFLECT_SKYLIT`); none: the test is left out.
    pub(crate) probe: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
}

/// After the title's program of that role, in `list` with the program's view
/// heap set. Replaces the list's compute root signature and pipeline; false
/// if it recorded nothing.
pub(crate) fn after(list: &HostList, role: Role, views: &Views) -> bool {
    use std::sync::atomic::Ordering;
    let Some(pass) = pass() else {
        return false;
    };
    let (level, constant) = match set() {
        Set::Off => return false,
        Set::Estimate(_) => (live::level(), 0.0f32),
        Set::Constant(_) => (0.0, live::level()),
    };
    // The reflections' stand-in needs the estimate's cells and points even
    // with the indirect light's turned down.
    let reflect = reflect_level();
    let lit = level > 0.0 || constant > 0.0;
    // Turned down to nothing while playing: the title's own output.
    let wanted = match role {
        Role::Reflect => reflect > 0.0 && GATHERED.load(Ordering::Relaxed),
        Role::Radiance | Role::Resolve => lit || reflect > 0.0,
        Role::Air => lit,
    };
    if !wanted {
        return false;
    }
    if role != Role::Radiance && constant == 0.0 && !KEPT.load(Ordering::Relaxed) {
        return false;
    }
    if role == Role::Air && (constant > 0.0 || air() == 0.0) {
        return false;
    }
    if role == Role::Reflect && views.size != GATHERED_SIZE.lock().map_or([0; 2], |s| *s) {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            tracing::warn!(size = ?views.size, "no stand-in for the reflections: another size than the diffuse light's");
        });
        return false;
    }
    static SAID: Mutex<u32> = Mutex::new(0);
    {
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if *said < 5 {
            *said += 1;
            tracing::info!(?role, size = ?views.size, level, constant, reflect, "a stand-in for the indirect light");
        }
    }
    list.keep(&pass.cells);
    list.keep(&pass.points);
    list.keep(&pass.stats);
    list.keep(&pass.skies);
    let words = if role == Role::Reflect {
        use crate::live::{REFLECT_LEAST, REFLECT_MOST, REFLECT_SKYLIT};
        let skylit = REFLECT_SKYLIT.get() && views.probe.is_some();
        reflect_words_gated(reflect, REFLECT_MOST.get().max(0.0), REFLECT_LEAST.get().max(0.0), views.size, 1.0, skylit)
    } else {
        let [strength, radius] = shade();
        let floats = [level, constant, strength, radius, 0.1, 0.45];
        let mut words = [0u32; 15];
        for (to, v) in words.iter_mut().zip(floats) {
            *to = v.to_bits();
        }
        words[6] = views.size[0];
        words[7] = views.size[1];
        words[8] = follow(role).to_bits();
        words[9] = 4.0f32.to_bits();
        words[10] = air().to_bits();
        words[11] = u32::from(crate::lightprobe::on());
        words[12] = settle().map_or(0.0, |s| s.jump).to_bits();
        words[13] = settle().map_or(0.0, |s| s.fresh).to_bits();
        words[14] = (frame_ms(role) / 1000.0).to_bits();
        words
    };
    let l = &list.list;
    // SAFETY: an open list with the heap of the views set; the title's
    // program has just used both views, so their textures are in the states
    // these views need; buffers the list keeps.
    unsafe {
        uav_barrier(l);
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, 15, words.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(1, views.depth);
        l.SetComputeRootDescriptorTable(2, views.image);
        l.SetComputeRootUnorderedAccessView(3, pass.cells.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(4, pass.points.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(5, pass.stats.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(6, pass.skies.GetGPUVirtualAddress());
        // (Read only with the sky-lit test on, which needs the probe.)
        if role == Role::Reflect {
            l.SetComputeRootDescriptorTable(7, views.probe.unwrap_or(views.depth));
        }
        let run = |pso: &ID3D12PipelineState, x, y, z| {
            l.SetPipelineState(pso);
            l.Dispatch(x, y, z);
            uav_barrier(l);
        };
        let [w, h] = [views.size[0].div_ceil(8), views.size[1].div_ceil(8)];
        match role {
            Role::Radiance => {
                run(&pass.keep, 8, 9, 1);
                run(&pass.mean, 1, 1, 1);
                KEPT.store(true, Ordering::Relaxed);
            }
            Role::Air => run(&pass.air, w, h, views.slices.div_ceil(2)),
            Role::Resolve => {
                if constant == 0.0 {
                    run(&pass.place, 8, 9, 1);
                    run(&pass.gather, 20, 45, 1);
                    run(&pass.tally, 20, 45, 1);
                    run(&pass.typical, 1, 1, 1);
                    GATHERED.store(true, Ordering::Relaxed);
                    if let Ok(mut size) = GATHERED_SIZE.lock() {
                        *size = views.size;
                    }
                }
                if lit {
                    run(&pass.raise, w, h, 1);
                }
            }
            Role::Reflect => {
                run(&pass.sky, 20, 45, 1);
                run(&pass.mirror, w, h, 1);
            }
        }
    }
    true
}

/// Whether the points have been gathered (by [`Role::Resolve`]) since the
/// start, and for a picture of what size: the reflections' stand-in reads
/// them and the cells' places.
static GATHERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static GATHERED_SIZE: Mutex<[u32; 2]> = Mutex::new([0; 2]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings() {
        assert_eq!(parse(""), Set::Off);
        assert_eq!(parse("off"), Set::Off);
        assert_eq!(parse("0"), Set::Off);
        assert_eq!(parse("0.8"), Set::Estimate(0.8));
        assert_eq!(parse("constant:0.3"), Set::Constant(0.3));
        assert_eq!(parse("constant:nan"), Set::Off);
    }

    #[test]
    fn roles_by_name() {
        assert_eq!(role(b"..CS_ScreenProbes_TemporalResolve_a911b49c_Wrapped.."), Some(Role::Resolve));
        assert_eq!(role(b"..CS_CacheScreenSpaceRadiance_eed2fc35.."), Some(Role::Radiance));
        assert_eq!(role(b"CS_AccumulateLocalLightInscatteringVolume_7e2f5eef"), Some(Role::Air));
        assert_eq!(role(b"CS_TemporalResolve"), None);
        assert_eq!(role(b"..CS_TemporalResolve2_Opaque_FrameStatistics_357e0818_Wrapped.."), Some(Role::Reflect));
        assert_eq!(role(b"CS_TemporalResolve2_Water_1234"), None);
    }

    /// The views the stand-in takes are among those the title's programs
    /// read (`VICTORY_TEST_CONTAINERS`: a folder of containers by hash,
    /// as the frame replayer keeps them: `C:\victory-captures\containers`).
    #[test]
    #[ignore = "needs the title's containers"]
    fn the_views_are_read_by_the_programs() {
        use victory_shader::{Container, FourCC, ResourceType, RootType};
        let folder = std::env::var("VICTORY_TEST_CONTAINERS").unwrap_or_else(|_| r"C:\victory-captures\containers".into());
        let used = |hash: &str| {
            let bytes = std::fs::read(format!("{folder}\\{hash}.cdxil")).expect("the container");
            let c = Container::parse(&bytes).expect("a container");
            let part = c.part(FourCC::DXIL).or(c.part(FourCC::ACCC)).expect("a program");
            let programs = victory_shader::native_programs(part.data).expect("programs");
            programs.into_iter().flat_map(|p| p.used).collect::<Vec<_>>()
        };
        let has = |used: &[victory_shader::UsedResource], kind: ResourceType, (slot, at): (u8, u32)| {
            used.iter().any(|u| u.kind == kind && u.root == RootType::Table && (u.slot, u.table_offset_dwords) == (slot, at))
        };
        // CS_ScreenProbes_TemporalResolve_ReflectiveCaustics.
        let resolve = used("34fb51b8a0312e82");
        for u in resolve.iter().filter(|u| u.slot == 0) {
            eprintln!("resolve {:?} {:?} slot {} at {}", u.kind, u.root, u.slot, u.table_offset_dwords);
        }
        assert!(has(&resolve, ResourceType::Uav, LIGHT) && has(&resolve, ResourceType::Srv, DEPTH));
        // CS_TemporalResolve2_Opaque_FrameStatistics.
        let reflect = used("71883e40620a567a");
        for u in &reflect {
            eprintln!("{:?} {:?} slot {} at {}", u.kind, u.root, u.slot, u.table_offset_dwords);
        }
        assert!(REFLECTED.iter().any(|&at| has(&reflect, ResourceType::Uav, at)), "the reflections");
        assert!(has(&reflect, ResourceType::Srv, REFLECT_DEPTH), "the depth");
    }

    /// Every pass compiles with the system's compiler (no device needed).
    #[test]
    fn the_passes_compile() {
        for (part, entry) in [
            ("KEEP", s!("keep")),
            ("KEEP", s!("mean")),
            ("PLACE", s!("place")),
            ("GATHER", s!("gather")),
            ("TITLE", s!("tally")),
            ("TITLE", s!("typical")),
            ("RAISE", s!("raise")),
            ("AIR", s!("clear_air")),
            ("SKY", s!("sky_share")),
            ("MIRROR", s!("mirror")),
        ] {
            crate::host::compile(&format!("#define {part}\n{SOURCE}"), entry, s!("cs_5_1"))
                .unwrap_or_else(|e| panic!("{part}: {e}"));
        }
        // The replayer reads the title's own light where the passes put it,
        // past the light probe's sums, in the 256 bytes they have.
        assert!(SOURCE.contains(&format!("#define TITLE_AT {TITLE_AT}\n")));
        assert!(SOURCE.contains(&format!("#define SCALE_AT {SCALE_AT}\n")));
        assert!(SOURCE.contains(&format!("#define PROBE_AT {PROBE_AT}\n")));
        const { assert!(TITLE_AT >= 16 && TITLE_AT + 8 <= SCALE_AT && SCALE_AT + 4 <= PROBE_AT && PROBE_AT + 16 <= 256) };
    }

    #[test]
    fn reflect_settings() {
        assert_eq!(reflect_parse(None), REFLECT_DEFAULT);
        assert_eq!(reflect_parse(Some("on")), 1.0);
        assert_eq!(reflect_parse(Some("0.5")), 0.5);
        assert_eq!(reflect_parse(Some("off")), 0.0);
        assert_eq!(reflect_parse(Some("0")), 0.0);
        let words = reflect_words(0.7, 2.0, 0.25, [2560, 1440]);
        assert_eq!(f32::from_bits(words[0]), 0.7);
        assert_eq!((words[6], words[7]), (2560, 1440));
        assert_eq!((f32::from_bits(words[9]), f32::from_bits(words[10])), (2.0, 0.25));
        assert_eq!(f32::from_bits(words[13]), 1.0);
        let old = reflect_words_gated(0.7, 2.0, 0.25, [2560, 1440], 1.0, false);
        assert_eq!(f32::from_bits(old[13]), 0.0);
    }

    /// The passes compile with the system's compiler and the host takes them.
    #[test]
    fn the_passes_build() {
        let Some(host) = host() else {
            return;
        };
        make(&host.device, |bytes| host.uav_buffer(bytes)).expect("the passes");
    }
}
