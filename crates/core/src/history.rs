/// Simple snapshot-based Undo/Redo stack for Stage 2.
/// Will evolve into delta-compressed commands in later stages for 50k+ objects.
pub struct UndoStack<T: Clone> {
    undo: Vec<T>,
    redo: Vec<T>,
    max_depth: usize,
}

impl<T: Clone> UndoStack<T> {
    pub fn new(max_depth: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            max_depth: max_depth.max(1),
        }
    }

    pub fn push(&mut self, state: T) {
        if self.undo.len() >= self.max_depth {
            self.undo.remove(0);
        }
        self.undo.push(state);
        self.redo.clear();
    }

    pub fn undo(&mut self, current: T) -> Option<T> {
        let prev = self.undo.pop()?;
        self.redo.push(current);
        Some(prev)
    }

    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.redo.pop()?;
        self.undo.push(current);
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_redo_round_trip() {
        let mut stack = UndoStack::new(10);
        let mut val = 1;
        stack.push(val);
        val = 2;
        stack.push(val);
        val = 3;

        assert!(stack.can_undo());
        val = stack.undo(val).unwrap();
        assert_eq!(val, 2);
        val = stack.undo(val).unwrap();
        assert_eq!(val, 1);
        assert!(!stack.can_undo());

        assert!(stack.can_redo());
        val = stack.redo(val).unwrap();
        assert_eq!(val, 2);
    }
}
