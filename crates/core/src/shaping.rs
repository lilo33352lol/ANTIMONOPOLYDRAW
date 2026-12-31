use serde::{Deserialize, Serialize};

/// CorelDRAW Shaping / Boolean operations (Stage 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BooleanOp {
    Weld,
    Trim,
    Intersect,
    Simplify,
    FrontMinusBack,
    BackMinusFront,
    Boundary,
}

impl BooleanOp {
    pub fn label(self) -> &'static str {
        match self {
            BooleanOp::Weld => "Объединить (Weld)",
            BooleanOp::Trim => "Обрезать (Trim)",
            BooleanOp::Intersect => "Пересечение (Intersect)",
            BooleanOp::Simplify => "Упростить (Simplify)",
            BooleanOp::FrontMinusBack => "Перед минус зад",
            BooleanOp::BackMinusFront => "Зад минус перед",
            BooleanOp::Boundary => "Внешний контур",
        }
    }
}
