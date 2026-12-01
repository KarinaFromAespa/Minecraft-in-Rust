//! Java Edition 1.21.3 animation metadata and sprite tick selection.
//! Parsed with the 1.21.3 `AnimationMetadataSectionSerializer` rules
//! (Gson, not the 1.21.4 codec): a present-but-null value is read and
//! rejected, never treated as absent; a frame entry that is neither a
//! number, a string/boolean primitive nor an object is skipped.
use crate::json::*;
use serde_json::value::RawValue;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnimationFrame {
    pub index: i32,
    pub time: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnimationMetadata {
    pub frames: Option<Vec<AnimationFrame>>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub frame_time: i32,
    pub interpolate: bool,
    /// Polytone's `mode` (wiki "Variant Textures"): what drives the animation instead of the
    /// game's ticks.
    pub mode: Option<ClipMode>,
}

/// What drives a Polytone animation (its `.png.mcmeta` `mode`): the whole animation stretched over
/// one cycle of the time of day, the weather, or an expression's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipMode {
    /// `day_time`: frame 0 at time 0, the last at the cycle's end, then again.
    DayTime { cycle: i64 },
    /// `screen_time`: the ticks the open screen has been open, over the cycle, held on the last
    /// frame once it has run (it doesn't loop, measured on the real mod).
    ScreenTime { cycle: i64 },
    /// `weather`: frame 0 in clear weather, 1 in rain, 2 in a storm (the rain and thunder levels
    /// added up), at most the last.
    Weather,
    /// A Polytone expression: its value's fraction is how far through the animation it is.
    Expression(String),
    /// `game_time`, `season`: not driven; the animation runs on ticks.
    Unsupported(String),
}

/// The values [`ClipMode`]s read this frame.
pub struct ModeInputs<'a> {
    pub day_time: i64,
    /// The ticks the open screen has been open (0 without one).
    pub screen_time: i64,
    /// The rain level plus the thunder level, 0 to 2.
    pub weather: f32,
    /// An expression's value this frame, by its source.
    pub expression: &'a dyn Fn(&str) -> Option<f64>,
}

fn optional<'a>(object: &Object<'a>, name: &str) -> Option<&'a RawValue> {
    object.get(name).copied().filter(|v| v.get() != "null")
}
/// A vanilla field as 1.21.3's Gson reader sees it: a missing key is
/// absent, but a present-but-null value is read and rejected by
/// `GsonHelper.convertTo*` — it is never treated as absent the way a
/// codec's optional field would treat it.
fn present<'a>(object: &Object<'a>, name: &str) -> Result<Option<&'a RawValue>> {
    match object.get(name).copied() {
        Some(v) if v.get() == "null" => Err(error("animation field is null")),
        value => Ok(value),
    }
}
/// Gson's number reading, as 1.21.3's `GsonHelper.convertToInt` uses it, in
/// two stages. First `JsonReader.peekNumber` classifies the token: a token
/// of 1024+ chars, or one whose wrapping i64 scan hits zero mid-number
/// (the accumulated value wraps to exactly 0, which the scanner reads as
/// a leading zero), is an unquoted literal, not a number — `convertToInt`
/// then throws `JsonSyntaxException`. Otherwise
/// `LazilyParsedNumber.intValue` reads it: `Integer.parseInt`, then
/// `(int) Long.parseLong`, then `new BigDecimal(value).intValue()` —
/// exact decimal digits, truncated toward zero, low 32 bits. The
/// BigDecimal exponent is a scale, not an int: `1e2147483648` reads as 0,
/// and `1e100` is 0 because 10^100 is divisible by 2^32. There is no f64
/// saturation anywhere in the chain.
fn gson_int(raw: &RawValue) -> Result<i32> {
    let token = raw.get();
    if !matches!(token.as_bytes().first(), Some(b'-' | b'0'..=b'9')) {
        return Err(error("animation number is not numeric"));
    }
    if !native_number_token(token) {
        return Err(error("animation number is an unquoted literal"));
    }
    if let Ok(value) = token.parse::<i32>() {
        return Ok(value);
    }
    if let Ok(value) = token.parse::<i64>() {
        return Ok(value as i32);
    }
    let (mantissa, exponent) = token.split_once(['e', 'E']).unwrap_or((token, "0"));
    let exponent: i64 = exponent
        .parse()
        .map_err(|_| error("invalid animation number"))?;
    let negative = mantissa.starts_with('-');
    let mantissa = mantissa.strip_prefix('-').unwrap_or(mantissa);
    let fractional = mantissa
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let scale = fractional as i64 - exponent;
    let digits = mantissa.bytes().filter(|c| *c != b'.');
    let count = mantissa.len() - usize::from(mantissa.contains('.'));
    let take = (count as i64 - scale.max(0)).max(0) as usize;
    let mut value = 0u32;
    for digit in digits.take(take) {
        value = value.wrapping_mul(10).wrapping_add(u32::from(digit - b'0'));
    }
    if scale < 0 {
        // 10^32 and larger are divisible by 2^32.
        value = if scale <= -32 {
            0
        } else {
            value.wrapping_mul(10u32.wrapping_pow((-scale) as u32))
        };
    }
    Ok(if negative {
        value.wrapping_neg()
    } else {
        value
    } as i32)
}
/// Gson's `JsonPrimitive.getAsBoolean`, as 1.21.3's
/// `GsonHelper.convertToBoolean` uses it: any primitive converts, true
/// only for the boolean `true` or the string `"true"` (case-insensitive);
/// objects, arrays and null throw.
fn gson_bool(raw: &RawValue) -> Result<bool> {
    let text = raw.get();
    match text.as_bytes().first() {
        Some(b'"') => {
            let value: String = serde_json::from_str(text)?;
            Ok(value.eq_ignore_ascii_case("true"))
        }
        Some(b't' | b'f' | b'-' | b'0'..=b'9') => Ok(text.eq_ignore_ascii_case("true")),
        _ => Err(error("animation boolean is not a primitive")),
    }
}
/// A 1.21.3 size field (`width`, `height`): absent or exactly -1 means
/// unknown (`UNKNOWN_SIZE`); anything else must be a positive int
/// (`GsonHelper.getAsInt` with default -1, validated 1..MAX when present
/// and not -1).
fn size_field(fields: &Object, name: &str) -> Result<Option<i32>> {
    match present(fields, name)? {
        None => Ok(None),
        Some(v) => {
            let size = gson_int(v)?;
            if size == -1 {
                Ok(None)
            } else if size < 1 {
                Err(error("animation size outside codec range"))
            } else {
                Ok(Some(size))
            }
        }
    }
}
impl AnimationMetadata {
    /// Decode the animation section itself, with the 1.21.3
    /// `AnimationMetadataSectionSerializer` rules. `frametime` defaults to
    /// 1 and must be 1..MAX; `width`/`height` default to unknown (-1) and
    /// must be 1..MAX when present; `interpolate` defaults to false; a
    /// frame is a plain index (unvalidated, like the serializer's primitive
    /// branch) or an object with a required `index` (0..MAX) and an
    /// optional `time` (1..MAX when present). Null or array frame entries
    /// are skipped, as the serializer's `getFrame` returns null for them.
    pub fn from_json(text: &str) -> Result<Self> {
        let raw: &RawValue = serde_json::from_str(text)?;
        let fields = object(raw)?;
        let frames = match present(&fields, "frames")? {
            Some(v) => Some(
                array(v)?
                    .into_iter()
                    .map(|v| match v.get().as_bytes().first().copied() {
                        Some(b'{') => {
                            let fields = object(v)?;
                            let time = match present(&fields, "time")? {
                                Some(v) => {
                                    let time = gson_int(v)?;
                                    if time < 1 {
                                        return Err(error(
                                            "animation frame time outside codec range",
                                        ));
                                    }
                                    Some(time)
                                }
                                None => None,
                            };
                            let index = gson_int(required(&fields, "index")?)?;
                            if index < 0 {
                                return Err(error("animation frame index outside codec range"));
                            }
                            Ok(Some(AnimationFrame { index, time }))
                        }
                        Some(b'-') | Some(b'0'..=b'9') => Ok(Some(AnimationFrame {
                            index: gson_int(v)?,
                            time: None,
                        })),
                        // A string or boolean primitive is not a number:
                        // Gson's convertToInt throws. Anything else here is
                        // JsonNull or a JsonArray, for which getFrame
                        // returns null and the entry is skipped.
                        Some(b'"') | Some(b't') | Some(b'f') => {
                            Err(error("animation frame is not numeric"))
                        }
                        _ => Ok(None),
                    })
                    .collect::<Result<Vec<_>>>()
                    .map(|frames| frames.into_iter().flatten().collect::<Vec<_>>())?,
            ),
            None => None,
        };
        let frame_time = match present(&fields, "frametime")? {
            Some(v) => {
                let time = gson_int(v)?;
                if time < 1 {
                    return Err(error("animation frametime outside codec range"));
                }
                time
            }
            None => 1,
        };
        Ok(Self {
            frames,
            width: size_field(&fields, "width")?,
            height: size_field(&fields, "height")?,
            frame_time,
            interpolate: match present(&fields, "interpolate")? {
                Some(v) => gson_bool(v)?,
                None => false,
            },
            mode: optional(&fields, "mode")
                .and_then(|v| serde_json::from_str::<String>(v.get()).ok())
                .map(|mode| {
                    let cycle = optional(&fields, "time_cycle_duration")
                        .and_then(|v| serde_json::from_str::<f64>(v.get()).ok())
                        .filter(|c| *c >= 1.0)
                        .map_or(24_000, |c| c as i64);
                    match mode.as_str() {
                        "day_time" => ClipMode::DayTime { cycle },
                        "weather" => ClipMode::Weather,
                        "screen_time" => ClipMode::ScreenTime { cycle },
                        "game_time" | "season" => ClipMode::Unsupported(mode),
                        _ => ClipMode::Expression(mode),
                    }
                }),
        })
    }

    pub fn frame_size(&self, image_width: i32, image_height: i32) -> [i32; 2] {
        match (self.width, self.height) {
            (Some(w), Some(h)) => [w, h],
            (Some(w), None) => [w, image_height],
            (None, Some(h)) => [image_width, h],
            (None, None) => [image_width.min(image_height); 2],
        }
    }

    /// Build the animation after image/frame dimensions have been validated by
    /// the resource loader. Out-of-image indices are removed, preserving order
    /// and repeats. Zero or one remaining entries mean static physical frame 0.
    pub fn clip(&self, physical_frames: u32) -> Result<Option<AnimationClip>> {
        if self.frame_time <= 0 {
            return Err(error("nonpositive default animation duration"));
        }
        let sequence: Vec<_> = match &self.frames {
            // An explicitly empty list fills like an absent one: vanilla
            // fills the frame list when forEachFrame yields nothing.
            Some(frames) if !frames.is_empty() => frames
                .iter()
                .filter_map(|v| {
                    let time = v.time.unwrap_or(self.frame_time);
                    (v.index >= 0 && (v.index as u32) < physical_frames && time > 0)
                        .then_some((v.index as u32, time as u32))
                })
                .collect(),
            _ => (0..physical_frames)
                .map(|i| (i, self.frame_time as u32))
                .collect(),
        };
        if sequence.len() <= 1 {
            return Ok(None);
        }
        let mut duration = 0u64;
        let ends = sequence
            .iter()
            .map(|&(_, time)| {
                duration = duration
                    .checked_add(u64::from(time))
                    .ok_or_else(|| error("animation duration overflow"))?;
                Ok(duration)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Some(AnimationClip {
            sequence,
            ends,
            duration,
            interpolate: self.interpolate,
            mode: self.mode.clone(),
        }))
    }
}

#[derive(Clone, Debug)]
pub struct AnimationClip {
    sequence: Vec<(u32, u32)>,
    ends: Vec<u64>,
    duration: u64,
    interpolate: bool,
    mode: Option<ClipMode>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimationSample {
    pub sequence_index: usize,
    pub sub_frame: u32,
    pub frame: u32,
    pub next_frame: u32,
    pub dirty: bool,
    pub needs_draw: bool,
    /// `dirty` is the frame changing on this tick (or the first frame);
    /// `needs_draw` is whether 1.21.3 uploads on this tick — a changed
    /// frame on a roll, or an interpolated blend on a tick that stays in
    /// the frame while the next frame differs. A roll to the same index,
    /// and a blend between two copies of the same frame, upload nothing.
    pub interpolation_millis: u32,
}
impl AnimationClip {
    pub fn sequence(&self) -> &[(u32, u32)] {
        &self.sequence
    }
    pub fn duration(&self) -> u64 {
        self.duration
    }
    pub fn interpolates(&self) -> bool {
        self.interpolate
    }
    pub fn mode(&self) -> Option<&ClipMode> {
        self.mode.as_ref()
    }

    /// Random access to the state after `tick` native ticks. Binary search avoids
    /// advancing every missed tick when a render frame takes longer than 50 ms.
    pub fn sample(&self, tick: u64) -> AnimationSample {
        let time = tick % self.duration;
        let index = self.ends.partition_point(|end| *end <= time);
        let start = if index == 0 { 0 } else { self.ends[index - 1] };
        let sub_frame = (time - start) as u32;
        let (frame, duration) = self.sequence[index];
        let previous = (index + self.sequence.len() - 1) % self.sequence.len();
        let dirty = tick == 0 || (sub_frame == 0 && frame != self.sequence[previous].0);
        let next_frame = self.sequence[(index + 1) % self.sequence.len()].0;
        AnimationSample {
            sequence_index: index,
            sub_frame,
            frame,
            next_frame,
            dirty,
            // 1.21.3's ticker uploads a new frame only when the roll
            // changes the index, and an interpolated frame only while it
            // stays in a frame whose next frame differs; anything else
            // uploads nothing, even with interpolate on.
            needs_draw: dirty || (self.interpolate && sub_frame != 0 && frame != next_frame),
            interpolation_millis: ((sub_frame as f32 / duration as f32) * 1000.0) as u32,
        }
    }
}

impl AnimationClip {
    /// What a Polytone-driven animation shows now (measured on the real mod, Polytone
    /// 26.3-6.8.6: with four frames, times 0, 6000, 12000 and 18000 show frames 0 to 3, an
    /// expression `0.6` frame 2 and `2` frame 0, clear weather frame 0, rain frame 1 and a storm,
    /// even after 15 seconds, frame 2); `None` for a plain animation, which runs on ticks.
    pub fn sample_mode(&self, inputs: &ModeInputs) -> Option<AnimationSample> {
        let fraction = match self.mode.as_ref()? {
            ClipMode::DayTime { cycle } => day_fraction(inputs.day_time, *cycle),
            ClipMode::ScreenTime { cycle } => {
                (inputs.screen_time.max(0) as f64 / *cycle as f64).min(1.0 - f64::EPSILON)
            }
            ClipMode::Weather => {
                let last = self.sequence.len() - 1;
                let index = (inputs.weather.max(0.0) as usize).min(last);
                let start = if index == 0 { 0 } else { self.ends[index - 1] };
                return Some(self.sample(start));
            }
            ClipMode::Expression(source) => (inputs.expression)(source)?.rem_euclid(1.0),
            ClipMode::Unsupported(_) => return None,
        };
        Some(self.sample_fraction(fraction))
    }

    /// The state `fraction` (0 to 1) of the way through the whole animation, mixing within a
    /// frame by how far into it that is.
    fn sample_fraction(&self, fraction: f64) -> AnimationSample {
        let time = fraction.clamp(0.0, 1.0) * self.duration as f64;
        let mut sample = self.sample((time as u64).min(self.duration - 1));
        let (_, frame_time) = self.sequence[sample.sequence_index];
        let start = if sample.sequence_index == 0 {
            0
        } else {
            self.ends[sample.sequence_index - 1]
        };
        let into = ((time - start as f64) / f64::from(frame_time)).clamp(0.0, 1.0);
        sample.interpolation_millis = (into * 1000.0) as u32;
        sample
    }
}

fn day_fraction(day_time: i64, cycle: i64) -> f64 {
    day_time.rem_euclid(cycle) as f64 / cycle as f64
}

#[cfg(test)]
mod mode_tests {
    use super::*;

    fn clip(mcmeta: &str) -> AnimationClip {
        AnimationMetadata::from_json(mcmeta)
            .unwrap()
            .clip(4)
            .unwrap()
            .unwrap()
    }

    fn frame(clip: &AnimationClip, day_time: i64, weather: f32, value: f64) -> u32 {
        let expression = move |_: &str| Some(value);
        clip.sample_mode(&ModeInputs {
            day_time,
            screen_time: day_time,
            weather,
            expression: &expression,
        })
        .unwrap()
        .frame
    }

    #[test]
    fn polytone_modes_pick_the_frames_the_real_mod_shows() {
        let day = clip(r#"{"frametime": 1, "mode": "day_time"}"#);
        let frames: Vec<u32> = [0, 6000, 12_000, 18_000, 30_000]
            .map(|t| frame(&day, t, 0.0, 0.0))
            .into();
        assert_eq!(frames, [0, 1, 2, 3, 1]);
        // 26.3-6.8.6, four frames over 200 ticks: 40 ticks open show the first, and from ten
        // seconds on the last, even after 27 (it doesn't loop).
        let screen = clip(r#"{"frametime": 1, "mode": "screen_time", "time_cycle_duration": 200}"#);
        let frames: Vec<u32> = [0, 40, 200, 360, 540]
            .map(|t| frame(&screen, t, 0.0, 0.0))
            .into();
        assert_eq!(frames, [0, 0, 3, 3, 3]);
        let value = clip(r#"{"frametime": 1, "mode": "0.6"}"#);
        assert_eq!(frame(&value, 0, 0.0, 0.6), 2);
        assert_eq!(frame(&value, 0, 0.0, 2.0), 0);
        let weather = clip(r#"{"frametime": 1, "mode": "weather"}"#);
        let frames: Vec<u32> = [0.0, 1.0, 2.0].map(|w| frame(&weather, 0, w, 0.0)).into();
        assert_eq!(frames, [0, 1, 2]);
        // Three frames: clear, rain and storm are the first, the middle and the last.
        let three = AnimationMetadata::from_json(r#"{"frametime": 1, "mode": "weather"}"#)
            .unwrap()
            .clip(3)
            .unwrap()
            .unwrap();
        let frames: Vec<u32> = [0.0, 1.0, 2.0].map(|w| frame(&three, 0, w, 0.0)).into();
        assert_eq!(frames, [0, 1, 2]);
        // A plain animation and the modes not driven yet run on ticks.
        assert!(
            clip(r#"{"frametime": 1}"#)
                .sample_mode(&ModeInputs {
                    day_time: 0,
                    screen_time: 0,
                    weather: 0.0,
                    expression: &|_| None
                })
                .is_none()
        );
        assert!(
            clip(r#"{"frametime": 1, "mode": "season"}"#)
                .sample_mode(&ModeInputs {
                    day_time: 0,
                    screen_time: 0,
                    weather: 0.0,
                    expression: &|_| None
                })
                .is_none()
        );
    }

    #[test]
    fn a_custom_cycle_stretches_the_day() {
        let day = clip(r#"{"frametime": 1, "mode": "day_time", "time_cycle_duration": 1000}"#);
        assert_eq!(frame(&day, 250, 0.0, 0.0), 1);
        assert_eq!(frame(&day, 1250, 0.0, 0.0), 1);
    }
}

#[cfg(test)]
mod serializer_tests {
    use super::*;

    fn parsed(mcmeta: &str) -> AnimationMetadata {
        AnimationMetadata::from_json(mcmeta).unwrap()
    }

    #[test]
    fn a_present_null_is_read_not_skipped() {
        // 1.21.3's GsonHelper reads a present key and convertTo* throws on
        // JsonNull; only a missing key takes the default.
        for mcmeta in [
            r#"{"frametime": null}"#,
            r#"{"width": null}"#,
            r#"{"height": null}"#,
            r#"{"interpolate": null}"#,
            r#"{"frames": null}"#,
            r#"{"frames": [{"index": 0, "time": null}]}"#,
        ] {
            assert!(
                AnimationMetadata::from_json(mcmeta).is_err(),
                "{mcmeta} must be rejected"
            );
        }
        assert_eq!(parsed(r#"{"frametime": 1}"#).frame_time, 1);
        assert_eq!(parsed(r#"{}"#).frame_time, 1);
        assert_eq!(parsed(r#"{}"#).width, None);
    }

    #[test]
    fn explicit_minus_one_size_is_unknown() {
        // The serializer defaults width/height to UNKNOWN_SIZE (-1) and
        // only validates when the value is not -1.
        let meta = parsed(r#"{"width": -1, "height": 8}"#);
        assert_eq!((meta.width, meta.height), (None, Some(8)));
        assert_eq!(meta.frame_size(16, 64), [16, 8]);
        assert_eq!(parsed(r#"{"width": -1}"#).frame_size(16, 64), [16, 16]);
        for mcmeta in [r#"{"width": 0}"#, r#"{"width": -2}"#, r#"{"height": 0}"#] {
            assert!(
                AnimationMetadata::from_json(mcmeta).is_err(),
                "{mcmeta} must be rejected"
            );
        }
    }

    #[test]
    fn null_or_array_frame_entries_are_skipped() {
        // getFrame returns null for anything neither primitive nor object,
        // and the serializer drops null frames.
        let meta = parsed(r#"{"frames": [null, [1], 0]}"#);
        assert_eq!(
            meta.frames,
            Some(vec![AnimationFrame {
                index: 0,
                time: None
            }])
        );
        assert!(parsed(r#"{"frames": [null]}"#).frames.unwrap().is_empty());
        // A string or boolean primitive is not a number: convertToInt throws.
        for mcmeta in [r#"{"frames": ["x"]}"#, r#"{"frames": [true]}"#] {
            assert!(
                AnimationMetadata::from_json(mcmeta).is_err(),
                "{mcmeta} must be rejected"
            );
        }
    }

    #[test]
    fn a_primitive_frame_index_is_unvalidated() {
        // The serializer's primitive branch has no range check; the index
        // only drops out later, when the sprite clips it to the image.
        let meta = parsed(r#"{"frames": [-1, 0, 1]}"#);
        assert_eq!(meta.frames.as_ref().unwrap()[0].index, -1);
        let clip = meta.clip(2).unwrap().unwrap();
        assert_eq!(clip.sequence(), &[(0, 1), (1, 1)]);
        // The object branch does validate: index is required and 0..MAX.
        for mcmeta in [
            r#"{"frames": [{"index": -1}]}"#,
            r#"{"frames": [{}]}"#,
            r#"{"frames": [{"time": 2}]}"#,
        ] {
            assert!(
                AnimationMetadata::from_json(mcmeta).is_err(),
                "{mcmeta} must be rejected"
            );
        }
    }

    #[test]
    fn gson_integers_follow_bigdecimal() {
        // LazilyParsedNumber.intValue: parseInt, then (int) parseLong,
        // then BigDecimal.intValue — exact digits, truncated, low 32 bits.
        assert_eq!(parsed(r#"{"width": 4294967297}"#).width, Some(1));
        assert_eq!(parsed(r#"{"width": 9223372036854775809}"#).width, Some(1));
        assert_eq!(parsed(r#"{"width": 1.9}"#).width, Some(1));
        assert_eq!(parsed(r#"{"width": 4294967312.9}"#).width, Some(16));
        // 10^100 and 10^9999 are divisible by 2^32, so they read as 0.
        for mcmeta in [
            r#"{"width": 1e100}"#,
            r#"{"width": 1e9999}"#,
            r#"{"width": 1e10000}"#,
            r#"{"width": 1e2147483647}"#,
            r#"{"frametime": 1e100}"#,
        ] {
            assert!(
                AnimationMetadata::from_json(mcmeta).is_err(),
                "{mcmeta} must be rejected"
            );
        }
        // The BigDecimal exponent is a scale, not an int: 1e2147483648
        // reads as 0 (10^2147483648 is divisible by 2^32), so it is an
        // invalid size here but a valid primitive index below.
        assert!(AnimationMetadata::from_json(r#"{"width": 1e2147483648}"#).is_err());
        assert!(AnimationMetadata::from_json(r#"{"frametime": 1e-9999}"#).is_err());
        assert!(AnimationMetadata::from_json(r#"{"width": -0.9}"#).is_err());
        // A 1023-digit repunit wraps to a negative int, so it is not a size.
        assert!(
            AnimationMetadata::from_json(&format!(r#"{{"width": {}}}"#, "1".repeat(1023))).is_err()
        );
        // An exponent of 2^31 reads as 0, so it is a valid primitive index.
        assert_eq!(
            parsed(r#"{"frames": [1e2147483648]}"#).frames,
            Some(vec![AnimationFrame {
                index: 0,
                time: None
            }])
        );
        // The JsonReader scanner rejects these as numbers: 2^64 + 1 and
        // 10^64 + 1 both wrap the i64 scan to exactly zero mid-number, and
        // a 1024-digit token overflows the reader's buffer — each is an
        // unquoted literal, so convertToInt throws.
        for mcmeta in [
            format!(r#"{{"width": {}}}"#, 1844674407370955161601u128),
            format!(r#"{{"width": -{}}}"#, 1844674407370955161601u128),
            format!(r#"{{"width": {}}}"#, "1".repeat(1024)),
            format!(r#"{{"width": 1{}1}}"#, "0".repeat(64)),
            format!(r#"{{"frames": [{}, 0]}}"#, 1844674407370955161601u128),
            format!(r#"{{"frames": [1{}1, 0]}}"#, "0".repeat(64)),
            format!(r#"{{"frames": [{}, 0]}}"#, "1".repeat(1024)),
        ] {
            assert!(
                AnimationMetadata::from_json(&mcmeta).is_err(),
                "{mcmeta} must be rejected"
            );
        }
    }

    #[test]
    fn interpolate_reads_any_primitive_like_gson() {
        // JsonPrimitive.getAsBoolean: true only for boolean true or the
        // string "true"; every other primitive reads as false.
        assert!(!parsed(r#"{"interpolate": 1}"#).interpolate);
        assert!(!parsed(r#"{"interpolate": 1.9}"#).interpolate);
        assert!(!parsed(r#"{"interpolate": 0}"#).interpolate);
        assert!(parsed(r#"{"interpolate": "true"}"#).interpolate);
        assert!(parsed(r#"{"interpolate": "True"}"#).interpolate);
        assert!(!parsed(r#"{"interpolate": "yes"}"#).interpolate);
        for mcmeta in [r#"{"interpolate": {}}"#, r#"{"interpolate": []}"#] {
            assert!(
                AnimationMetadata::from_json(mcmeta).is_err(),
                "{mcmeta} must be rejected"
            );
        }
    }

    #[test]
    fn an_empty_frames_list_fills_like_an_absent_one() {
        // Vanilla fills the frame list when forEachFrame yields nothing,
        // whether the key is absent, empty, or all entries were skipped.
        let clip = parsed(r#"{"frames": []}"#).clip(4).unwrap().unwrap();
        assert_eq!(clip.sequence(), &[(0, 1), (1, 1), (2, 1), (3, 1)]);
        let clip = parsed(r#"{"frames": [null]}"#).clip(4).unwrap().unwrap();
        assert_eq!(clip.sequence(), &[(0, 1), (1, 1), (2, 1), (3, 1)]);
    }

    #[test]
    fn needs_draw_follows_the_1_21_3_upload_decision() {
        // Two copies of the same frame, interpolating: the ticker rolls
        // to the same index and skips the blend between identical frames,
        // so no tick after the first uploads anything.
        let clip = parsed(r#"{"frames": [2, 2], "interpolate": true, "frametime": 1}"#)
            .clip(4)
            .unwrap()
            .unwrap();
        assert!(clip.sample(0).needs_draw);
        assert!(!clip.sample(1).needs_draw);
        assert!(!clip.sample(1).dirty);
        assert!(!clip.sample(2).needs_draw);
        // Distinct neighbours still blend on the ticks between rolls.
        let clip = parsed(r#"{"frames": [0, 1], "interpolate": true, "frametime": 2}"#)
            .clip(4)
            .unwrap()
            .unwrap();
        assert!(clip.sample(1).needs_draw);
        assert!(!clip.sample(1).dirty);
        assert!(clip.sample(2).needs_draw);
        assert!(clip.sample(2).dirty);
    }
}
