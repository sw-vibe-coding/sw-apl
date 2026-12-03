//! A value assigned to a coupled control variable, and the picture it
//! leaves to show.

use std::collections::BTreeMap;

use apl_e95_gddm::Picture;
use apl_e95_value::Array;

use crate::Shared;

impl Shared {
    /// `name←value` when `name` is a control variable coupled with AP
    /// 126: the request runs, and the control variable takes the return
    /// code vector and the data variable, if coupled, any characters
    /// returned. False for any other name, which the caller assigns.
    pub fn assign(
        &mut self,
        name: &str,
        value: &Array,
        vars: &mut BTreeMap<String, Array>,
    ) -> bool {
        let Some(suffix) = name.strip_prefix("CTL") else {
            return false;
        };
        if self.degree(name) != 2 {
            return false;
        }
        let dat = format!("DAT{suffix}");
        let coupled = self.degree(&dat) == 2;
        let (rc, text) = self.ap.request(value, vars.get(&dat).filter(|_| coupled));
        vars.insert(name.to_string(), rc);
        if let Some(text) = text.filter(|_| coupled) {
            vars.insert(dat, text);
        }
        true
    }

    /// The picture a request asked the screen to show, once.
    pub fn shown(&mut self) -> Option<Picture> {
        self.ap.gddm.shown.take()
    }

    /// The access control of `name`: AP 126's, 1 1 1 1 for a control
    /// variable and 0 0 0 0 for a data variable; 0 0 0 0 for any name
    /// not coupled.
    #[must_use]
    pub fn control(&self, name: &str) -> [i64; 4] {
        let ctl = self.degree(name) == 2 && name.starts_with("CTL");
        [i64::from(ctl); 4]
    }
}
