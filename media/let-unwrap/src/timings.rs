pub const CUTS: [f32; 10] = [
    0.000, 5.382, 12.041, 19.046, 25.276, 30.361, 36.548, 41.503, 47.503, 51.453,
];
pub const CAPTIONS: &[(f32, f32, &str)] = &[
    (
        0.275,
        4.992,
        "Every call can fail. Why does the happy path look like a staircase?",
    ),
    (
        5.567,
        9.243,
        "That’s what let unwrap is for. If the pattern matches, keep going.",
    ),
    (
        9.248,
        11.651,
        "If it doesn’t, return the value right there.",
    ),
    (
        12.226,
        15.771,
        "Fetch the user, decode the response, and check if they’re active.",
    ),
    (
        15.776,
        18.656,
        "Same three steps, all at the same indentation.",
    ),
    (
        19.231,
        22.993,
        "If decoding fails, that error goes straight back to the caller.",
    ),
    (22.998, 24.886, "The active check never runs."),
    (
        25.461,
        29.971,
        "Some gives you the name. None returns right there.",
    ),
    (
        30.546,
        34.588,
        "What the compiler emits: a tag check and a return.",
    ),
    (34.593, 36.158, "No extra helper call."),
    (36.733, 41.113, "The caller still has to handle the Error."),
    (
        41.688,
        45.084,
        "Use let unwrap inside a block, with option or result.",
    ),
    (45.090, 47.113, "For your own variants, keep the switch."),
    (
        47.688,
        50.583,
        "Unwrap the happy path. Keep the error. Move on.",
    ),
];
