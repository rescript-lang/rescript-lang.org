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
    "let getEmail = (contacts, i) => {",
    "  let? Some(contact) = contacts[i]",
    "  let? Some(email) = contact.emails[0]",
    "  Some(email->String.toLowerCase)",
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
    let header = 40.;
    let top_padding = 22.;
    let first_baseline = header + top_padding + size as f32;
    let h = first_baseline + row * lines.len().saturating_sub(1) as f32 + 31.;
    let rail = if warn { FIRE } else { TEAL };
    let rows = lines.iter().enumerate().take(shown).map(|(i, line)| {
        let yy = y + first_baseline + i as f32*row;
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
            <line x1={x} x2={x+w} y1={y+header} y2={y+header} stroke={RULE} />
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

fn title_card<'a>(t: f32, end: bool) -> Svgr<'a> {
    let move_in = ease(t / 0.55);
    let sweep = ease((t - 0.18) / 0.82);
    let q = ease((t - 0.10) / 0.46);
    svgr!(<g>
        <circle cx="640" cy="320" r={155.+move_in*77.} fill="#211332" opacity="0.62"/>
        <circle cx="640" cy="320" r={147.+move_in*119.} stroke={FIRE} stroke-opacity="0.28" fill="none"/>
        <g transform={Transform::translate(0.,24.*(1.-move_in))} opacity={move_in}>
            {text("let",398.,405.,202,PAPER,MONO,400)}
        </g>
        <g transform={Transform::translate(25.*(1.-q),0.)} opacity={q}>
            {text("?",762.,405.,202,FIRE,MONO,400)}
        </g>
        <rect x="402" y="445" width={1.+477.*sweep} height="6" rx="3" fill={FIRE}/>
        <g opacity={if end {ease((t-0.85)/0.45)} else {0.0}}>
            {center("rescript-lang.org",527.,22,MUTED,MONO)}
        </g>
    </g>)
}

fn exit_card<'a>(value: &'a str, exit: bool, t: f32) -> Svgr<'a> {
    let color = if exit { PINK } else { TEAL };
    let verb = if exit { "return" } else { "continue" };
    let move_in = ease(t / 0.26);
    let line = ease((t - 0.08) / 0.28);
    let label = ease((t - 0.25) / 0.23);
    svgr!(<g>
        <rect x="272" y="201" width="736" height="130" rx="18" fill={PANEL} stroke={RULE}/>
        <g transform={Transform::translate(0., (1.-move_in)*18.)} opacity={move_in}>
            {center(value,289.,74,color,MONO)}
        </g>
        <line x1="640" x2="640" y1="344" y2={344.+64.*line} stroke={color} stroke-width="4" stroke-linecap="round"/>
        <path d="M624 394 L640 410 L656 394" stroke={color} fill="none" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" opacity={label}/>
        <g transform={Transform::translate(0.,(1.-label)*12.)} opacity={label}>
            {center(verb,480.,36,PAPER,TITLE)}
        </g>
    </g>)
}

fn flow_node<'a>(s: &'a str, x: f32, border: &'a str, alpha: f32) -> Svgr<'a> {
    svgr!(<g opacity={alpha}>
        <rect x={x} y="222" width="252" height="102" rx="16" stroke={border} stroke-width="2" fill={PANEL}/>
        <text x={x+126.} y="284" text-anchor="middle" font-family={TITLE} font-weight="700" font-size="35" fill={PAPER}>{s}</text>
    </g>)
}

fn failure_flow<'a>(t: f32) -> Svgr<'a> {
    let err = ease((t - 0.64) / 0.34);
    let path = ease((t - 0.88) / 0.86);
    let show = ease((t - 1.42) / 0.34);
    let into = ease(t / 0.46);
    let route_x = 640. - 408. * ((path - 0.35) / 0.65).clamp(0., 1.);
    let route_y = 327. + 132. * (path / 0.35).clamp(0., 1.);
    let to_fetch = 296. + 83. * into;
    let dot_opacity = if path > 0.0 {
        0.71 + 0.29 * (1.0 - show)
    } else {
        0.0
    };
    svgr!(<g>
        <line x1="392" x2="514" y1="273" y2="273" stroke={RULE} stroke-width="3"/>
        <line x1="766" x2="888" y1="273" y2="273" stroke={RULE} stroke-width="3" stroke-dasharray="6 10" opacity={1.-0.68*err}/>
        <line x1="392" x2={392.+122.*into} y1="273" y2="273" stroke={TEAL} stroke-width="3"/>
        {flow_node("Fetch",140.,TEAL,1.)}
        {flow_node("Decode",514.,if err>0.15 {FIRE} else {SKY},1.)}
        {flow_node("Check",888.,RULE,1.-0.67*err)}
        <circle cx={to_fetch+133.} cy="273" r="5" fill={TEAL} opacity={1.-into}/>
        <path d="M640 327 V459 H228" fill="none" stroke={FIRE} stroke-width="3" opacity={0.19*err}/>
        <path d={format!("M640 327 V{route_y} H{route_x}")} fill="none" stroke={FIRE} stroke-width="4" stroke-linecap="round" opacity={err}/>
        <circle cx={route_x} cy={route_y} r="7" fill={PINK} opacity={dot_opacity}/>
        <g opacity={show} transform={Transform::translate(0.,(1.-show)*10.)}>
            <rect x="140" y="469" width="392" height="85" rx="13" fill="#211332" stroke={FIRE}/>
            {text("return Error(err)",171.,523.,29,PINK,MONO,400)}
        </g>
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
        1 if t < 2.7 => title_card(t, false),
        1 if t < 3.9 => exit_card("Ok(user)", false, t - 2.7),
        1 => exit_card("Error(err)", true, t - 3.9),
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
        3 => failure_flow(t),
        4 => code(
            "ReScript",
            OPTION,
            104.,
            182.,
            1072.,
            54.,
            31,
            5,
            if t < 2.45 {
                1
            } else if t < 4.7 {
                2
            } else {
                3
            },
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
        7 => center("Result and Option only.", 385., 76, PAPER, TITLE),
        _ => title_card(t, true),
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
        let progress = 1158. * (t / CUTS[9]).clamp(0., 1.);
        svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={W} height={H} viewBox="0 0 1280 720">
                <defs>
                    <radialGradient id="wash" cx="0.95" cy="0.1" r="0.83">
                        <stop offset="0" stop-color="#322038" />
                        <stop offset="1" stop-color={DARK} />
                    </radialGradient>
                </defs>
                <rect width="1280" height="720" fill="url(#wash)"/>
                {brand()}
                <rect x="61" y="684" width="1158" height="2" rx="1" fill={RULE} opacity="0.7"/>
                <rect x="61" y="684" width={progress+0.01} height="2" rx="1" fill={FIRE} opacity="0.8"/>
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
