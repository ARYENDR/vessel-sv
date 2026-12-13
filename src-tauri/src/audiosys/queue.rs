pub struct Queue {
    ordered: Vec<String>,
    order: Vec<String>,
    pointer: usize,
    repeat: Repeat,
    shuffle: Shuffle,
}

pub enum Repeat {
    Off,
    On,
    One,   // repeats one song
    Range, // repeats a range of songs
}

pub enum Shuffle {
    Off,
    On,
    TrueShuffle, // i dont wanna put True here
}
