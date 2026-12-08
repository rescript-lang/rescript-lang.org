use fframes::{
    AudioMap,
    AudioTimestamp::{Eof, Second},
    AudioTrack, Color, Duration, EncoderOptions, FFramesContext, Frame, RenderOptions,
    StaticMediaProvider, Svgr, Transform, Video, cli, include_media_dir, svgr,
};

mod timings;
use timings::{CAPTIONS, CUTS};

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
const BODY: &str = "DM Sans";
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
        let line_num = format!("{:02}",i+1);
        let chunks = tokens(line).into_iter().map(|(t,c,col)|
            text(t,x+73.+col as f32*size as f32*0.6001,yy,size,c,MONO,400)
        ).collect::<Vec<_>>();
        svgr!(
            <g>
                <rect x={x+10.} y={yy-size as f32+1.} width={w-20.} height={row-2.} rx="6" fill={INSET} opacity={hi}/>
                <rect x={x+10.} y={yy-size as f32+1.} width="3" height={row-2.} rx="1" fill={rail} opacity={hi}/>
                <text x={x+25.} y={yy} font-family={MONO} font-size="14" fill={MUTED}>{line_num}</text>
                {chunks}
            </g>
        )
    }).collect::<Vec<_>>();
    svgr!(
        <g>
            <rect x={x} y={y} width={w} height={h} rx="14" fill={PANEL} stroke={RULE} stroke-width="1.5"/>
            <line x1={x} x2={x+w} y1={y+40.} y2={y+40.} stroke={RULE} />
            <circle cx={x+22.} cy={y+20.} r="4" fill={FIRE} />
            <circle cx={x+36.} cy={y+20.} r="4" fill={RULE} />
            <circle cx={x+50.} cy={y+20.} r="4" fill={RULE} />
            {text(file,x+67.,y+25.,14,MUTED,MONO,400)}
            {rows}
        </g>
    )
}

fn pill<'a>(s: &'a str, x: f32, y: f32, w: f32, fg: &'a str, bg: &'a str) -> Svgr<'a> {
    svgr!(<g>
        <rect x={x} y={y} width={w} height="32" rx="8" fill={bg}/>
        {text(s,x+12.,y+21.,15,fg,MONO,400)}
    </g>)
}

fn pattern<'a>(time: f32) -> Svgr<'a> {
    let xs = (1..23)
        .map(|i| {
            let x = i as f32 * 56. - (time * 8.) % 56.;
            svgr!(<line x1={x} x2={x} y1="0" y2="720" stroke={RULE} stroke-opacity="0.22"/>)
        })
        .collect::<Vec<_>>();
    let ys = (1..13)
        .map(|i| {
            let y = i as f32 * 56.;
            svgr!(<line x1="0" x2="1280" y1={y} y2={y} stroke={RULE} stroke-opacity="0.22"/>)
        })
        .collect::<Vec<_>>();
    svgr!(<g>{xs}{ys}</g>)
}

fn brand<'a>() -> Svgr<'a> {
    svgr!(<g>
        <g transform="translate(61 36) scale(0.2714)">
            <path d="M113.911 8.644a21.176 21.176 0 0 0-4.652-4.631C103.75 0 95.881 0 80.144 0H37.759C22.023 0 14.155 0 8.644 4.013a20.679 20.679 0 0 0-4.631 4.631C0 14.154 0 22.022 0 37.78v42.364c0 15.736 0 23.6 4.013 29.115a21.176 21.176 0 0 0 4.631 4.652c5.51 4.014 13.378 4.014 29.115 4.014h42.385c15.736 0 23.6 0 29.115-4.014a21.739 21.739 0 0 0 4.652-4.652c4.014-5.509 4.014-13.378 4.014-29.115V37.78c-.005-15.758-.005-23.626-4.014-29.136Zm-59.3 71.565c0 3.688 0 5.553-.6 7.01a7.931 7.931 0 0 1-4.288 4.288c-1.458.6-3.3.6-7.011.6-3.688 0-5.553 0-7.01-.6a7.931 7.931 0 0 1-4.288-4.288c-.6-1.457-.6-3.322-.6-7.01V41.318c0-4.46 0-6.689.858-8.382a8 8 0 0 1 3.473-3.474c1.69-.857 3.924-.857 8.362-.857h11.106Zm25.3-23.137a14 14 0 1 1 14-14 13.99 13.99 0 0 1-13.981 14Z" fill={FIRE} fill-rule="evenodd"/>
        </g>
        {text("ReScript",104.,61.,27,PAPER,TITLE,700)}
        {text("/  LANGUAGE NOTES",231.,59.,14,MUTED,MONO,400)}
    </g>)
}

fn headline<'a>(title: &'a str, subtitle: &'a str) -> Svgr<'a> {
    svgr!(<g>
        {text(title,62.,155.,57,PAPER,TITLE,700)}
        {text(subtitle,64.,194.,22,MUTED,BODY,500)}
    </g>)
}

fn kick<'a>(s: &'a str, x: f32, y: f32, bright: bool) -> Svgr<'a> {
    let fg = if bright { DARK } else { PINK };
    let bg = if bright { PINK } else { "#321e32" };
    pill(s, x, y, 211., fg, bg)
}

fn step<'a>(
    num: &'a str,
    word: &'a str,
    state: &'a str,
    x: f32,
    y: f32,
    color: &'a str,
) -> Svgr<'a> {
    svgr!(<g>
        <rect x={x} y={y} width="343" height="92" rx="13" fill={PANEL} stroke={RULE}/>
        <rect x={x+14.} y={y+17.} width="50" height="55" rx="9" fill={INSET}/>
        {text(num,x+26.,y+50.,19,color,MONO,400)}
        {text(word,x+80.,y+40.,24,PAPER,TITLE,700)}
        {text(state,x+80.,y+67.,16,color,MONO,400)}
    </g>)
}

fn scene<'a>(n: usize, t: f32) -> Svgr<'a> {
    match n {
        0 => {
            let shown = (4 + (t * 3.) as usize).min(SWITCH.len());
            svgr!(<g>
                {kick("THE BEFORE",62.,130.,true)}
                {text("The error",61.,246.,68,PAPER,TITLE,700)}
                {text("staircase.",61.,325.,76,PINK,TITLE,700)}
                {text("Three steps. Three chances to bail.",63.,385.,22,MUTED,BODY,500)}
                {pill("FETCH   →   DECODE   →   CHECK",63.,442.,308.,TEAL,INSET)}
                {code("before.res",SWITCH,512.,126.,703.,34.,20,shown,if t>3. {7} else {1},true)}
            </g>)
        }
        1 => {
            let bounce = (1. - ease(t / 0.45)) * 33.;
            let underline = 230. + ease(t / 0.85) * 266.;
            svgr!(<g>
                {text("ONE SMALL SYNTAX",66.,154.,19,MUTED,MONO,400)}
                <g transform={Transform::translate(0,bounce)}>
                    {text("let",57.,366.,208,PAPER,MONO,400)}
                    {text("?",428.,366.,208,FIRE,MONO,400)}
                </g>
                <rect x="66" y="401" width={underline} height="9" rx="4" fill={FIRE}/>
                {text("Match it. Or get out early.",67.,473.,32,PAPER,TITLE,700)}
                <rect x="684" y="210" width="515" height="128" rx="18" fill={PANEL} stroke={RULE}/>
                {pill("MATCH",707.,229.,96.,TEAL,INSET)}
                {text("Bind the value. Continue.",707.,299.,28,PAPER,TITLE,700)}
                <rect x="684" y="356" width="515" height="128" rx="18" fill={PANEL} stroke={RULE}/>
                {pill("NO MATCH",707.,375.,114.,PINK,INSET)}
                {text("Return the failure as-is.",707.,445.,28,PAPER,TITLE,700)}
            </g>)
        }
        2 => {
            let row = if t < 2.1 {
                1
            } else if t < 4.2 {
                2
            } else if t < 6.2 {
                3
            } else {
                4
            };
            svgr!(<g>
                {headline("Same job. Flat code.","The result pipeline, in the order it runs.")}
                {code("getUser.res",UNWRAP,62.,222.,796.,44.,26,(row+2).min(6),row,false)}
                {step("01","Fetch","Ok(raw)",874.,222.,TEAL)}
                {step("02","Decode",if row>=2 {"Ok(user)"} else {"next"},874.,322.,if row>=2 {TEAL} else {MUTED})}
                {step("03","Check active",if row>=3 {"Ok()"} else {"next"},874.,422.,if row>=3 {TEAL} else {MUTED})}
            </g>)
        }
        3 => {
            let fail = t > 0.82;
            let skip = t > 2.2;
            svgr!(<g>
                {headline("What if decode fails?","The original error goes back to the caller.")}
                {step("01","Fetch","Ok(raw)",62.,237.,TEAL)}
                {step("02","Decode",if fail {"Error(err)"} else {"running"},446.,237.,if fail {PINK} else {SKY})}
                {step("03","Check active",if skip {"not run"} else {"waiting"},830.,237.,MUTED)}
                <path d="M406 283 H443 M791 283 H826" fill="none" stroke={RULE} stroke-width="3" />
                <path d="M617 331 V408 H411" fill="none" stroke={FIRE} stroke-width="4" opacity={if fail {1.} else {0.}} />
                <path d="M412 400 L400 408 L412 416 Z" fill={FIRE} opacity={if fail {1.} else {0.}} />
                <g opacity={if fail {1.} else {0.}}>
                    <rect x="62" y="378" width="337" height="67" rx="12" fill="#351d32" stroke={FIRE}/>
                    {text("Caller  ←  Error(err)",84.,421.,23,PINK,MONO,400)}
                    {text("Same Error. No next step.",64.,522.,26,PAPER,TITLE,700)}
                </g>
            </g>)
        }
        4 => svgr!(<g>
            {headline("Options get an exit, too.","There’s no change to how you represent missing values.")}
            {code("getName.res",OPTION,62.,227.,887.,52.,26,4,1,false)}
            {pill("Some(name)  →  continues",63.,546.,296.,TEAL,INSET)}
            {pill("None  →  returns None",385.,546.,258.,PINK,INSET)}
            {text("01",1000.,298.,54,TEAL,MONO,400)}
            {text("value",1002.,326.,19,MUTED,BODY,500)}
            {text("00",1000.,417.,54,PINK,MONO,400)}
            {text("missing",1002.,445.,19,MUTED,BODY,500)}
        </g>),
        5 => svgr!(<g>
            {headline("Show me the JavaScript.","A real excerpt from the compiled demo.")}
            {code("Demo.res.mjs",JAVASCRIPT,62.,224.,851.,61.,28,4,if t<2.8 {1} else {2},true)}
            {pill("01 / CHECK THE TAG",938.,255.,236.,SKY,INSET)}
            {pill("02 / RETURN IT",938.,311.,236.,PINK,INSET)}
            {text("No extra helper call for the unwrap.",63.,568.,28,PAPER,TITLE,700)}
        </g>),
        6 => svgr!(<g>
            {headline("The error is still typed.","A shorter function does not make the error disappear.")}
            {code("caller.res",CALLER,62.,235.,902.,53.,29,4,if t>1.3 {2} else {1},true)}
            {pill("HANDLE BOTH",988.,282.,168.,TEAL,INSET)}
            {text("Ok",990.,359.,40,TEAL,MONO,400)}
            {text("Error",990.,425.,40,PINK,MONO,400)}
        </g>),
        7 => svgr!(<g>
            {headline("Know where it fits.","One rule for the binding, one for the type.")}
            <rect x="62" y="242" width="555" height="211" rx="16" fill={PANEL} stroke={RULE}/>
            <rect x="637" y="242" width="579" height="211" rx="16" fill={PANEL} stroke={RULE}/>
            {pill("YES",84.,264.,73.,TEAL,INSET)}
            {text("Inside a block",84.,352.,36,PAPER,TITLE,700)}
            {text("Built-in option and result.",85.,405.,23,MUTED,BODY,500)}
            {pill("USE SWITCH",659.,264.,126.,PINK,INSET)}
            {text("Custom variants",660.,352.,36,PAPER,TITLE,700)}
            {text("Keep the full pattern match.",661.,405.,23,MUTED,BODY,500)}
            {text("Not a top-level binding.",64.,520.,27,PINK,TITLE,700)}
        </g>),
        _ => svgr!(<g>
            <rect x="62" y="127" width="1156" height="453" rx="26" fill="#211332" stroke={FIRE} stroke-width="2"/>
            {text("ReScript language notes",89.,179.,20,PINK,MONO,400)}
            {text("let?",83.,396.,185,PAPER,MONO,400)}
            <rect x="95" y="442" width={ease(t/1.)*396.+1.} height="8" rx="4" fill={FIRE}/>
            {text("Unwrap the happy path.",559.,275.,42,PAPER,TITLE,700)}
            {text("Keep the error.",559.,336.,42,PINK,TITLE,700)}
            {text("Move on.",559.,397.,42,PAPER,TITLE,700)}
            {text("rescript-lang.org",560.,485.,21,MUTED,MONO,400)}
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
        let caption = CAPTIONS
            .iter()
            .find(|(a, b, _)| t >= *a && t < *b)
            .map_or("", |(_, _, s)| *s);
        let show_cap = if caption.is_empty() { 0. } else { 1. };
        let active = (1154. * t / CUTS[9]).clamp(0., 1154.);
        let unit = format!("{:02} / 09", n + 1);
        svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={W} height={H} viewBox="0 0 1280 720">
                <defs>
                    <radialGradient id="wash" cx="0.95" cy="0.1" r="0.83">
                        <stop offset="0" stop-color="#322038" />
                        <stop offset="1" stop-color={DARK} />
                    </radialGradient>
                </defs>
                <rect width="1280" height="720" fill="url(#wash)"/>
                {pattern(t)}
                {brand()}
                <rect x="1112" y="38" width="105" height="28" rx="6" fill={INSET}/>
                <text x="1165" y="57" text-anchor="middle" font-family={MONO} font-size="13" fill={MUTED}>{unit}</text>
                <g transform={Transform::translate(0, (1.-intro)*15.)} opacity={0.76+intro*0.24}>{scene(n,local)}</g>
                <g opacity={show_cap}>
                    <rect x="63" y="622" width="1154" height="52" rx="11" fill={DARK} stroke={RULE}/>
                    <text x="640" y="654" text-anchor="middle" font-family={BODY} font-weight="500" font-size="25" fill={PAPER}>{caption}</text>
                </g>
                <rect x="63" y="690" width="1154" height="3" rx="1" fill={RULE}/>
                <rect x="63" y="690" width={active+0.01} height="3" rx="1" fill={FIRE}/>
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
