//! A selective specification carried out.

use apl_e95_lex::{Kind, Tok};
use apl_e95_places::{Places, descend, paired, put};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::target::{Step, peeled};

/// How the session evaluates an expression's tokens.
pub type Eval = fn(&[Tok], &mut State) -> AplResult<Option<(Array, bool)>>;

/// The name that stands for the tags while the selection is evaluated;
/// no one can type it.
const TAGS: &str = "\u{1}";

/// Carry out `left←n`, `left` the arrow's left side, whose name may
/// be a system variable's.
///
/// # Errors
/// VALUE ERROR for a name with no value; SYNTAX ERROR for a left side
/// that selects nothing; what the selection and the pairing report.
pub(crate) fn selective(left: &[Tok], n: &Array, st: &mut State, eval: Eval) -> AplResult<()> {
    let at = left[0].at;
    let inner = match left {
        [open, mid @ .., _] if open.kind == Kind::LParen => mid,
        _ => left,
    };
    let syntax = || AplError::new(ErrorKind::Syntax).at(at);
    let (rest, t, steps) = peeled(inner, st).ok_or_else(syntax)?;
    let name = match &rest[t].kind {
        Kind::Name(n) => n.clone(),
        Kind::Quad(q) => format!("⎕{q}"),
        _ => return Err(syntax()),
    };
    let sys = name.strip_prefix('⎕').map(|q| st.sys(q));
    let z = match sys.unwrap_or_else(|| st.vars.get(&name).cloned()) {
        _ if rest.len() == 1 && steps.is_empty() => Ok(n.clone()),
        None => Err(AplError::new(ErrorKind::Value)),
        Some(base) => replaced(base, (rest, t, &steps), n, st, eval),
    };
    st.assign(&name, &z.map_err(|e| e.at(at))?)
        .map_err(|e| e.at(at))
}

/// `base` with the positions the left side selects replaced by `n`:
/// the left side's tokens with the steps taken off, the place of the
/// name in them, and the steps.
fn replaced(
    mut base: Array,
    (mut toks, t, steps): (Vec<Tok>, usize, &[Step]),
    n: &Array,
    st: &mut State,
    eval: Eval,
) -> AplResult<Array> {
    let (prefix, subject, leaves) = followed(&base, steps, st, eval)?;
    if toks.len() == 1 && !leaves {
        put(&mut base, &prefix, Item::of(n.clone()));
        return Ok(base);
    }
    let mut places = Places::default();
    let tags = places.tags(&subject, &prefix, leaves);
    toks[t].kind = Kind::Name(TAGS.to_string());
    st.vars.insert(TAGS.to_string(), tags);
    let selected = eval(&toks, st);
    st.vars.remove(TAGS);
    let (selected, _) = selected?.ok_or_else(|| AplError::new(ErrorKind::Syntax))?;
    for (path, item) in paired(&selected, n, &places)? {
        put(&mut base, &path, item);
    }
    Ok(base)
}

/// The path the steps follow down from `base`, the array there, and
/// whether enlist asks for its simple scalars rather than its items.
fn followed(
    base: &Array,
    steps: &[Step],
    st: &mut State,
    eval: Eval,
) -> AplResult<(Vec<usize>, Array, bool)> {
    let (mut prefix, mut subject) = (Vec::new(), base.clone());
    for step in steps {
        let indexes = match step {
            Step::Enlist => return Ok((prefix, subject, true)),
            Step::First if subject.shape.is_empty() && subject.items[0].simple() => continue,
            Step::First => {
                let io = Item::Num(Number::Int(st.io));
                vec![Array::vector(vec![io; subject.shape.len()])]
            }
            Step::Pick(toks) => picked(toks, st, eval)?,
        };
        for index in indexes {
            let (below, place) = descend(&subject, &index, st.io)?;
            prefix.push(place);
            subject = below;
        }
    }
    Ok((prefix, subject, false))
}

/// Pick's left argument: an index for each depth it goes down.
fn picked(toks: &[Tok], st: &mut State, eval: Eval) -> AplResult<Vec<Array>> {
    let (path, _) = eval(toks, st)?.ok_or_else(|| AplError::new(ErrorKind::Syntax))?;
    Ok(path.items.iter().map(Item::array).collect())
}
