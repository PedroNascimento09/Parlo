#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Expression {
    #[default]
    None,
    Level(f32),
    Shape(f32),
}

impl Expression {
    pub(super) fn level(self) -> Option<f32> {
        match self {
            Expression::Level(level) => Some(level),
            _ => None,
        }
    }

    pub(super) fn shape(self) -> Option<f32> {
        match self {
            Expression::Shape(level) => Some(level),
            _ => None,
        }
    }
}
