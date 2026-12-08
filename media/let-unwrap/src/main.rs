use fframes::{
    AudioMap,
    AudioTimestamp::{Eof, Second},
    AudioTrack, Color, Duration, EncoderOptions, FFramesContext, Frame, RenderOptions,
    StaticMediaProvider, Svgr, Transform, Video, cli, include_media_dir, svgr,
};

mod timings;
use timings::CUTS;

include_media_dir!(pub struct Media, "media");

const W: usize = 1280;
const H: usize = 720;
const FIRE: &str = "#e6484f";
const PINK: &str = "#fbb8bb";
const PAPER: &str = "#fafbfc";
const DARK: &str = "#0b0d22";
const PANEL: &str = "#14162c";
const INSET: &str = "#232538";
const RULE: &str = "#3c3d4e";
const MUTED: &str = "#a9abbc";
const VIOLET: &str = "#b984db";
const SKY: &str = "#a5c3ff";
const TEAL: &str = "#61e1b4";
const GOLD: &str = "#f0c27b";
const TITLE: &str = "Inter 24pt";
const MONO: &str = "JetBrains Mono";

const SWITCH: &[&str] = &[
    "switch await fetchUser(id) {",
    "  | Error(e) => Error(e)",
    "  | Ok(raw) =>",
    "    switch decodeUser(raw) {",
    "    | Error(e) => Error(e)",
    "    | Ok(user) =>",
    "      switch await ensureUserActive(user) {",
    "      | Error(e) => Error(e)",
    "      | Ok() => Ok(user)",
    "      }",
    "    }",
    "}",
];
const UNWRAP: &[&str] = &[
    "let getUser = async id => {",
    "  let? Ok(raw) = await fetchUser(id)",
    "  let? Ok(user) = decodeUser(raw)",
    "  let? Ok() = await ensureUserActive(user)",
    "  Ok(user)",
    "}",
];
const OPTION: &[&str] = &[
    "let getName = index => {",
    "  let? Some(name) = activeUsers->Array.get(index)",
    "  Some(name)",
    "}",
];
const JAVASCRIPT: &[&str] = &[
    "let user = UsersMjs.decodeUser(raw._0);",
    "if (user.TAG !== \"Ok\") {",
    "  return user;",
    "}",
];
const CALLER: &[&str] = &[
    "switch await getUser(id) {",
    "| Ok(user) => showUser(user)",
    "| Error(err) => showError(err)",
    "}",
];

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn text<'a>(
    s: &'a str,
    x: f32,
    y: f32,
    size: usize,
    color: &'a str,
    font: &'a str,
    weight: usize,
) -> Svgr<'a> {
    svgr!(<text x={x} y={y} font-family={font} font-size={size} font-weight={weight} fill={color}>{s}</text>)
}

fn tokens(line: &str) -> Vec<(&str, &str, usize)> {
    let bs = line.as_bytes();
    let mut i = 0;
    let mut out = vec![];
    while i < bs.len() {
        let start = i;
        if bs[i] == b' ' {
            i += 1;
            continue;
        }
        i += 1;
        if bs[start] == b'"' {
            while i < bs.len() && bs[i] != b'"' {
                i += 1;
            }
            i = (i + 1).min(bs.len());
        } else if bs[start].is_ascii_alphanumeric() || bs[start] == b'_' {
            while i < bs.len() && (bs[i].is_ascii_alphanumeric() || bs[i] == b'_' || bs[i] == b'?')
            {
                i += 1;
            }
        }
        let word = &line[start..i];
        let color = match word {
            "let?" => PINK,
            "let" | "await" | "async" | "switch" | "if" | "return" => VIOLET,
            "Ok" | "Some" => TEAL,
            "Error" | "None" => PINK,
            _ if word.starts_with('"') => GOLD,
            "fetchUser" | "decodeUser" | "ensureUserActive" | "getUser" | "getName" => SKY,
            _ => PAPER,
        };
        out.push((word, color, start));
    }
    out
}

fn code<'a>(
    file: &'a str,
    lines: &'a [&'a str],
    x: f32,
    y: f32,
    w: f32,
    row: f32,
    size: usize,
    shown: usize,
    highlight: usize,
    warn: bool,
) -> Svgr<'a> {
    let h = 63. + row * lines.len() as f32 + 13.;
    let rail = if warn { FIRE } else { TEAL };
    let rows = lines.iter().enumerate().take(shown).map(|(i, line)| {
        let yy = y + 67. + i as f32*row;
        let hi = if i==highlight {1.0} else {0.0};
        let chunks = tokens(line).into_iter().map(|(t,c,col)|
            text(t,x+39.+col as f32*size as f32*0.6001,yy,size,c,MONO,400)
        ).collect::<Vec<_>>();
        svgr!(
            <g>
                <rect x={x+10.} y={yy-size as f32+1.} width={w-20.} height={row-2.} rx="6" fill={INSET} opacity={hi}/>
                <rect x={x+10.} y={yy-size as f32+1.} width="3" height={row-2.} rx="1" fill={rail} opacity={hi}/>
                {chunks}
            </g>
        )
    }).collect::<Vec<_>>();
    svgr!(
        <g>
            <rect x={x} y={y} width={w} height={h} rx="14" fill={PANEL} stroke={RULE} stroke-width="1.5"/>
            <line x1={x} x2={x+w} y1={y+40.} y2={y+40.} stroke={RULE} />
            <circle cx={x+22.} cy={y+20.} r="4" fill={FIRE} />
            {text(file,x+38.,y+25.,14,MUTED,MONO,400)}
            {rows}
        </g>
    )
}

fn brand<'a>() -> Svgr<'a> {
    svgr!(<g>
        <g transform="translate(61 36) scale(0.2714)">
            <path d="M113.911 8.644a21.176 21.176 0 0 0-4.652-4.631C103.75 0 95.881 0 80.144 0H37.759C22.023 0 14.155 0 8.644 4.013a20.679 20.679 0 0 0-4.631 4.631C0 14.154 0 22.022 0 37.78v42.364c0 15.736 0 23.6 4.013 29.115a21.176 21.176 0 0 0 4.631 4.652c5.51 4.014 13.378 4.014 29.115 4.014h42.385c15.736 0 23.6 0 29.115-4.014a21.739 21.739 0 0 0 4.652-4.652c4.014-5.509 4.014-13.378 4.014-29.115V37.78c-.005-15.758-.005-23.626-4.014-29.136Zm-59.3 71.565c0 3.688 0 5.553-.6 7.01a7.931 7.931 0 0 1-4.288 4.288c-1.458.6-3.3.6-7.011.6-3.688 0-5.553 0-7.01-.6a7.931 7.931 0 0 1-4.288-4.288c-.6-1.457-.6-3.322-.6-7.01V41.318c0-4.46 0-6.689.858-8.382a8 8 0 0 1 3.473-3.474c1.69-.857 3.924-.857 8.362-.857h11.106Zm25.3-23.137a14 14 0 1 1 14-14 13.99 13.99 0 0 1-13.981 14Z" fill={FIRE} fill-rule="evenodd"/>
        </g>
        {text("ReScript",104.,61.,27,PAPER,TITLE,700)}
    </g>)
}

fn center<'a>(s: &'a str, y: f32, size: usize, color: &'a str, font: &'a str) -> Svgr<'a> {
    let weight = if font == TITLE { 700 } else { 400 };
    svgr!(<text x="640" y={y} text-anchor="middle" font-family={font} font-size={size} font-weight={weight} fill={color}>{s}</text>)
}

fn title_card<'a>() -> Svgr<'a> {
    svgr!(<g>
        {text("let",398.,405.,202,PAPER,MONO,400)}
        {text("?",762.,405.,202,FIRE,MONO,400)}
    </g>)
}

fn exit_card<'a>(value: &'a str, exit: bool) -> Svgr<'a> {
    let color = if exit { PINK } else { TEAL };
    let verb = if exit { "return" } else { "continue" };
    svgr!(<g>
        {center(value,329.,108,color,MONO)}
        <path d="M624 379 L640 395 L656 379 M640 362 V395" stroke={color} fill="none" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
        {center(verb,460.,36,PAPER,TITLE)}
    </g>)
}

fn scene<'a>(n: usize, t: f32) -> Svgr<'a> {
    match n {
        0 => code(
            "ReScript",
            SWITCH,
            144.,
            103.,
            992.,
            40.,
            25,
            (6 + (t * 2.5) as usize).min(SWITCH.len()),
            usize::MAX,
            false,
        ),
        1 if t < 2.7 => title_card(),
        1 if t < 3.9 => exit_card("Ok(user)", false),
        1 => exit_card("Error(err)", true),
        2 => {
            let row = if t < 1.4 {
                1
            } else if t < 2.7 {
                2
            } else if t < 4.1 {
                3
            } else {
                usize::MAX
            };
            let shown = if t < 1.4 {
                2
            } else if t < 2.7 {
                3
            } else if t < 3.5 {
                4
            } else {
                6
            };
            code(
                "ReScript", UNWRAP, 104., 168., 1072., 50., 33, shown, row, false,
            )
        }
        3 if t < 1.9 => code("ReScript", UNWRAP, 104., 168., 1072., 50., 33, 6, 2, true),
        3 => exit_card("Error(err)", true),
        4 => code(
            "ReScript",
            OPTION,
            104.,
            213.,
            1072.,
            54.,
            31,
            4,
            if t < 3.5 { 1 } else { usize::MAX },
            false,
        ),
        5 => code(
            "Generated JavaScript",
            JAVASCRIPT,
            104.,
            205.,
            1072.,
            60.,
            35,
            4,
            if t < 3.2 { 1 } else { 2 },
            true,
        ),
        6 => code("ReScript", CALLER, 104., 213., 1072., 54., 35, 4, 2, true),
        7 if t < 3.4 => center("Inside a block.", 385., 79, PAPER, TITLE),
        7 => center("Custom variant? Use switch.", 385., 72, PAPER, TITLE),
        _ => svgr!(<g>
            {title_card()}
            <g transform="translate(536 434)">
                {brand()}
            </g>
        </g>),
    }
}

#[derive(Debug)]
struct LetVideo;

impl Video for LetVideo {
    const WIDTH: usize = W;
    const HEIGHT: usize = H;
    const FPS: usize = 30;
    const BACKGROUND_COLOR: Color = Color::WHITE;
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(CUTS[9])
    }
    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([AudioTrack::new("voice-and-pulse.mp3", Second(0.)..Eof).gain_db(3.4)])
    }
    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let n = (CUTS.partition_point(|v| *v <= t).saturating_sub(1)).min(8);
        let local = t - CUTS[n];
        let intro = ease(local / 0.25);
        svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={W} height={H} viewBox="0 0 1280 720">
                <defs>
                    <radialGradient id="wash" cx="0.95" cy="0.1" r="0.83">
                        <stop offset="0" stop-color="#322038" />
                        <stop offset="1" stop-color={DARK} />
                    </radialGradient>
                </defs>
                <rect width="1280" height="720" fill="url(#wash)"/>
                <g transform={Transform::translate(0, (1.-intro)*10.)}>{scene(n,local)}</g>
            </svg>
        )
    }
}

fn main() -> std::process::ExitCode {
    let media = Media::prepare().expect("fonts and audio");
    let video = LetVideo;
    let cmd = cli::new(
        &video,
        RenderOptions {
            media: Some(&media),
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[("crf", "19"), ("preset", "fast"), ("tune", "animation")]),
                ..Default::default()
            },
            ..Default::default()
        },
    );
    #[cfg(all(target_os = "macos", feature = "metal"))]
    {
        use fframes_skia_renderer::{SkiaFFramesRenderer, SkiaPipelineConfig, metal::SkiaMetalCtx};
        let gpu = SkiaMetalCtx::new(W, H).expect("Metal GPU context");
        return cmd
            .backend(
                SkiaFFramesRenderer::new_metal(&gpu, SkiaPipelineConfig::default())
                    .expect("Metal renderer"),
            )
            .run();
    }
    #[cfg(not(all(target_os = "macos", feature = "metal")))]
    cmd.run()
}
