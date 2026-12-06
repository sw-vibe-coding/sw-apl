//! `)LIBS`, `)HELP` and `)DIALECT`.

/// The commands (E) has, with what each does, for `)HELP`.
const HELP: [(&str, &str); 15] = [
    (
        "CLEAR",
        ")CLEAR -- A CLEAR WORKSPACE. THE SESSION'S ⎕PW STAYS.",
    ),
    (
        "WSID",
        ")WSID [[LIB] NAME] -- THE ACTIVE WORKSPACE'S NAME, OR A NEW ONE.",
    ),
    (
        "SAVE",
        ")SAVE [[1] NAME] -- KEEP THE ACTIVE WORKSPACE IN LIBRARY 1.",
    ),
    (
        "LOAD",
        ")LOAD [LIB] NAME -- A SAVED WORKSPACE REPLACES THE ACTIVE ONE.",
    ),
    (
        "COPY",
        ")COPY [LIB] NAME [NAMES] -- OBJECTS FROM A SAVED WORKSPACE.",
    ),
    (
        "DROP",
        ")DROP [1] NAME -- REMOVE A WORKSPACE FROM LIBRARY 1.",
    ),
    (
        "LIB",
        ")LIB [LIB] -- THE WORKSPACES IN A LIBRARY: 1 YOURS, 2 SUPPLIED.",
    ),
    ("FNS", ")FNS -- THE FUNCTIONS' NAMES."),
    ("VARS", ")VARS -- THE VARIABLES' NAMES."),
    ("ERASE", ")ERASE NAMES -- REMOVE VARIABLES AND FUNCTIONS."),
    ("OFF", ")OFF -- END THE SESSION."),
    (
        "LIBS",
        ")LIBS -- THE LIBRARIES, BY NUMBER AND NAME. SW-APL'S OWN.",
    ),
    (
        "HELP",
        ")HELP [COMMAND] -- THE COMMANDS, OR ONE. SW-APL'S OWN.",
    ),
    ("DIALECT", ")DIALECT -- THE MODE: (E) '95. SW-APL'S OWN."),
    (
        "TOPICS",
        "(E) '95 IS IBM APL2 ON A 3279. ∇ OPENS A DEFINITION; AP 126 DRAWS.",
    ),
];

/// The answer to sw-apl's own command `name` with `args`, if it is one.
#[must_use]
pub fn command(name: &str, args: &[&str]) -> Option<Vec<String>> {
    Some(match (name, args) {
        ("LIBS", []) => vec!["1 USER".to_string(), "2 SUPPLIED".to_string()],
        ("HELP", _) => help(args),
        ("DIALECT", []) => vec!["(E) '95".to_string()],
        _ => return None,
    })
}

/// `)HELP`: the commands, a line each; `)HELP NAME`, that one.
fn help(args: &[&str]) -> Vec<String> {
    match args {
        [] => std::iter::once("SYSTEM COMMANDS IN (E) '95. )HELP NAME FOR ONE.".to_string())
            .chain(
                HELP.iter()
                    .filter(|(n, _)| *n != "TOPICS")
                    .map(|(_, t)| (*t).to_string()),
            )
            .collect(),
        [name] => {
            let name = name.trim_start_matches(')').to_uppercase();
            let page = HELP.iter().find(|(n, _)| *n == name);
            vec![page.map_or_else(|| format!("NO HELP FOR {name}"), |(_, t)| (*t).to_string())]
        }
        _ => vec!["INCORRECT COMMAND".to_string()],
    }
}
