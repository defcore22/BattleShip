// protocol.rs

pub mod ingame {
    pub const HIT: u8 = 1;
    pub const MISS: u8 = 2;
    pub const NO_HIT: u8 = 3;
    pub const WIN: u8 = 100;
}
pub mod game {
    pub const HOST: u8 = 1;
    pub const JOIN: u8 = 2;
    pub const LIST_GAME: u8 = 3;
}

// pub mod host {
//     pub const CREATE: u8 = 1;
//     pub const START: u8 = 2;
//     pub const CLOSE: u8 = 3;
// }

// pub mod client {
//     pub const JOIN: u8 = 10;
//     pub const READY: u8 = 11;
//     pub const LEAVE: u8 = 12;
// }

// pub mod game {
//     pub const YOUR_TURN: u8 = 20;
//     pub const MOVE: u8 = 21;
//     pub const GAME_OVER: u8 = 22;
// }
