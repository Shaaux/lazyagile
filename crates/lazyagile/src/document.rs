use rules::Text;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DocumentLine {
    pub bars: usize,
    pub indent: usize,
    pub marker: String,
    pub pieces: Vec<Piece>,
    pub keeps_spaces: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub text: Text,
    pub look: Look,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Plain,
    Bold,
    Link,
    Quiet,
}

impl Piece {
    pub fn new(text: &str, look: Look) -> Self {
        Self {
            text: Text::clean(text),
            look,
        }
    }
}
