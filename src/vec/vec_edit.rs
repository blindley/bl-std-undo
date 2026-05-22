use undo::Edit;

use super::compound::CompoundEdit;
use super::extend::{Extend, UnExtend};

pub enum VecEdit<T> {
    Compound(CompoundEdit<T>),
    Extend(Extend<T>),
    UnExtend(UnExtend<T>),
}

impl<T> VecEdit<T> {
    pub fn new_compound(edits: Vec<VecEdit<T>>) -> Self {
        Self::Compound(CompoundEdit::new(edits))
    }

    pub fn new_extend(elements: Vec<T>) -> Self {
        Self::Extend(Extend::new(elements))
    }

    pub fn new_unextend(len: usize) -> Self {
        Self::UnExtend(UnExtend::new(len))
    }
}

impl<T> Edit for VecEdit<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        match self {
            Self::Compound(edit) => edit.edit(target),
            Self::Extend(edit) => edit.edit(target),
            Self::UnExtend(edit) => edit.edit(target),
        }
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        match self {
            Self::Compound(edit) => edit.undo(target),
            Self::Extend(edit) => edit.undo(target),
            Self::UnExtend(edit) => edit.undo(target),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_edit() {
        test_extend();
        test_unextend();
    }

    fn test_extend() {
        let mut v = vec![0, 1, 2];
        let mut edit = VecEdit::new_extend(vec![3, 4]);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
        edit.undo(&mut v);
        assert_eq!(v, vec![0, 1, 2]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
    }

    fn test_unextend() {
        let mut v = vec![0, 1, 2, 3, 4];
        let mut edit = VecEdit::new_unextend(2);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1, 2]);
        edit.undo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1, 2]);
    }
}
