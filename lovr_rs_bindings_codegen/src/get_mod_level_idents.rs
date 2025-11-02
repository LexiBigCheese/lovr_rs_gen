use std::collections::HashSet;

use crate::LovrModule;

pub fn get_mod_level_idents(module: &LovrModule) -> HashSet<String> {
    module
        .enums
        .iter()
        .map(|x| x.name.clone())
        .chain(module.functions.iter().map(|x| x.name.clone()))
        .chain(module.objects.iter().map(|x| x.name.clone()))
        .collect()
}
