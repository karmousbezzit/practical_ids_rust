// Made by `cargo run --example blocklists -- <path to practical_ids>/blocklists` from the block lists
// of the Practical IDs specification. The words come from the collections named in
// LICENSE-LDNOOBW and LICENSE-cuss beside this file.

pub(crate) const BLOCKLISTS: &[(&str, &[&str])] = &[
    (
        "ar",
        &[
            "AYRE", "DA3ARA", "GAWAD", "HAQEER", "KAWWAD", "MANYAK", "METNAK", "NEEK", "TARMA",
            "WA3RA",
        ],
    ),
    (
        "cs",
        &["CHUJ", "CURAK", "JEBAT", "KUNDA", "KURVA", "MRDAT", "MRDKA"],
    ),
    ("de", &["HURE", "KACKE", "KANAKE", "NEGER", "NUTTE"]),
    (
        "en",
        &[
            "BEANER", "BUGGER", "BUTT", "CRAP", "CUM", "CUNT", "DAMN", "DUMB", "DYKE", "FAG",
            "FART", "FCK", "FUC", "FUCK", "FUK", "HEEB", "JAP", "KAFFER", "KKK", "KRAP", "KUNT",
            "KYKE", "PERV", "PHUK", "PHUQ", "PUKE", "QUEEF", "QUEER", "RAGHEAD", "RAPE", "REDNECK",
            "RETARD", "TARD", "TRANNY", "TURD", "TWAT", "WANK", "WETBACK", "WTF", "XXX",
        ],
    ),
    (
        "es",
        &[
            "CACA", "CAGADA", "CAGAR", "CHUCHA", "MAMADA", "PUTA", "RAMERA", "VERGA",
        ],
    ),
    ("fi", &["KYRPA", "NARTTU", "NEKRU", "RUNKATA", "RUNKKU"]),
    (
        "fr",
        &[
            "CACA", "CHATTE", "EMMERDE", "FDP", "MERDE", "NEGRE", "NTM", "PEDE", "PUTE",
            "TABARNAK", "TAPETTE", "TEUB", "TEUCH",
        ],
    ),
    (
        "hi",
        &[
            "BHADVA", "BHADVE", "CHUDE", "CHUT", "GAAND", "GANDU", "KUTTA", "RAAND",
        ],
    ),
    ("hu", &["KURVA"]),
    (
        "it",
        &[
            "CACCA", "CAGARE", "CAGATA", "CHECCA", "MERDA", "NEGRA", "PUTTANA", "TERRUN",
        ],
    ),
    ("nl", &["HUFTER", "KUT", "NEUKEN", "TEEF"]),
    ("no", &["FAEN", "KUK"]),
    (
        "pl",
        &[
            "CHUJ", "DUPA", "DUPEK", "HUJ", "JEBAC", "JEBANY", "KURWA", "KURWY",
        ],
    ),
    (
        "pt",
        &[
            "BABACA", "BUCETA", "CACETE", "CAGAR", "MERDA", "PUNHETA", "PUTA", "XANA", "XERECA",
        ],
    ),
    ("sv", &["KUK", "NEGER", "RUNKA"]),
    ("tr", &["YARAK"]),
];
