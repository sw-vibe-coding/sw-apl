//! Tags for positions.

use apl_e95_value::{Array, Item, Number};

/// The paths a selection's tags stand for: tag `k` is `paths[k - 1]`.
#[derive(Debug, Default)]
pub struct Places {
    pub paths: Vec<Vec<usize>>,
}

impl Places {
    /// The tags of `a`'s items, under `prefix`: an array shaped as
    /// `a`; or, for `leaves`, of every simple scalar in it, in order, a
    /// vector, as enlist gives them.
    pub fn tags(&mut self, a: &Array, prefix: &[usize], leaves: bool) -> Array {
        let mut tags = Vec::new();
        if leaves {
            self.walk(a, prefix, &mut tags);
            return Array::vector(tags);
        }
        tags.extend((0..a.items.len()).map(|k| self.tag([prefix, &[k]].concat())));
        Array {
            shape: a.shape.clone(),
            items: tags,
            proto: None,
        }
    }

    fn walk(&mut self, a: &Array, prefix: &[usize], tags: &mut Vec<Item>) {
        for (k, item) in a.items.iter().enumerate() {
            let path = [prefix, &[k]].concat();
            match item {
                Item::Nest(b) => self.walk(b, &path, tags),
                _ => tags.push(self.tag(path)),
            }
        }
    }

    /// A new tag for `path`.
    fn tag(&mut self, path: Vec<usize>) -> Item {
        self.paths.push(path);
        Item::Num(Number::Int(i64::try_from(self.paths.len()).unwrap_or(0)))
    }
}
