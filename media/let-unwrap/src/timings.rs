pub const CUTS: [f32; 10] = [
    0.000, 6.872, 12.493, 20.701, 27.574, 32.289, 38.723, 43.741, 49.432, 53.792,
];
pub const CAPTIONS: &[(f32, f32, &str)] = &[
    (0.385, 2.816, "Still writing a switch for every Result?"),
    (
        2.821,
        6.482,
        "Three calls. Three error branches. One staircase.",
    ),
    (
        7.107,
        12.103,
        "Meet let?. Match a value, then take the early exit.",
    ),
    (
        12.728,
        18.433,
        "Fetch the user. Decode it. Check it’s active.",
    ),
    (18.438, 20.311, "The happy path stays flat."),
    (
        20.936,
        25.317,
        "Decode fails. The same Error goes back to the caller.",
    ),
    (25.322, 27.184, "The active check never runs."),
    (
        27.809,
        31.899,
        "Some gives you the name. None returns right there.",
    ),
    (
        32.524,
        38.333,
        "Actual generated JS: a tag check and a return.",
    ),
    (38.958, 43.351, "The caller still handles the Error."),
    (
        43.976,
        49.042,
        "Use it in a block with option or result. Custom variant? Use switch.",
    ),
    (
        49.667,
        52.922,
        "Unwrap the happy path. Keep the error. Move on.",
    ),
];
