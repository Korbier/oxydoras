//! Hors de Windows, il n'y a pas encore de sortie son. Le reste marche : le fichier est relu, les pistes et les paramètres répondent.

use crate::audio::mixer::Mixer;

pub(super) enum Device {}

impl Device {
    pub fn open(_: impl FnOnce(u32) -> Mixer) -> Result<Self, String> {
        Err("le son en direct n'existe que sous Windows pour l'instant".into())
    }

    pub fn is_lost(&self) -> bool {
        match *self {}
    }
}
