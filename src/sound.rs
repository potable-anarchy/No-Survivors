// A frame's sound events are a bitset. Simultaneous impacts of the same kind
// share a voice so a burst at close range doesn't overwhelm the mixer.
macro_rules! samples {
    ($($key:ident: $name:literal, $gain:literal;)*) => {
        #[repr(u32)]
        #[derive(Clone, Copy)]
        pub enum Sound { $($key,)* }
        pub const SAMPLES: &[(&[u8], f32)] = &[
            $((include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".wav")), $gain),)*
        ];
    }
}

samples! {
    Pistol: "pistolshot", 0.27;
    Auto: "autopistol", 0.24;
    Shotgun: "shotgun", 0.32;
    Rifle: "rifle", 0.3;
    Silenced: "silencer_2", 0.33;
    Reload: "reload", 0.12;
    Hit: "bloodsprayshort", 0.28;
    Pickup: "weaponpickup", 0.35;
    Time: "powerup", 0.35;
    Key: "keys", 0.28;
    Open: "dooropen", 0.25;
    Close: "doorclose", 0.22;
    Step: "footstep", 0.08;
    Empty: "outofammo", 0.12;
    Break: "furniturecrash2", 0.25;
    Glass: "glass05", 0.23;
}

impl Sound {
    pub fn bit(self) -> u32 {
        1 << self as u32
    }
}
