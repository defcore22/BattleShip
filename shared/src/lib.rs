// protocol.rs

pub mod ingame {
    pub const HIT: u8 = 1;
    pub const MISS: u8 = 2;
    // pub const NO_HIT: u8 = 3;
    pub const WIN: u8 = 100;
}
pub mod game {
    pub const HOST: u8 = 1;
    pub const JOIN: u8 = 2;
    pub const LIST_GAME: u8 = 3;
}
