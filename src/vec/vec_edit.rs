use undo::Edit;

use super::compound::CompoundEdit;
use super::extend::{Extend, UnExtend};
use super::insert::{Insert, UnInsert};
use super::resize::Resize;

pub enum VecEdit<T: Clone> {
    Compound(CompoundEdit<T>),
    Extend(Extend<T>),
    UnExtend(UnExtend<T>),
    Insert(Insert<T>),
    UnInsert(UnInsert<T>),
    Resize(Resize<T>),
}

impl<T: Clone> VecEdit<T> {
    pub fn new_compound(edits: Vec<VecEdit<T>>) -> Self {
        Self::Compound(CompoundEdit::new(edits))
    }

    pub fn new_extend(elements: Vec<T>) -> Self {
        Self::Extend(Extend::new(elements))
    }

    pub fn new_unextend(len: usize) -> Self {
        Self::UnExtend(UnExtend::new(len))
    }

    pub fn new_insert(insertions: Vec<(usize, T)>) -> Self {
        Self::Insert(Insert::new(insertions))
    }

    pub fn new_uninsert(removals: Vec<usize>) -> Self {
        Self::UnInsert(UnInsert::new(removals))
    }

    pub fn new_resize(new_len: usize, value: T) -> Self {
        Self::Resize(Resize::new(new_len, value))
    }
}

impl<T: Clone> Edit for VecEdit<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        match self {
            Self::Compound(edit) => edit.edit(target),
            Self::Extend(edit) => edit.edit(target),
            Self::UnExtend(edit) => edit.edit(target),
            Self::Insert(edit) => edit.edit(target),
            Self::UnInsert(edit) => edit.edit(target),
            Self::Resize(edit) => edit.edit(target),
        }
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        match self {
            Self::Compound(edit) => edit.undo(target),
            Self::Extend(edit) => edit.undo(target),
            Self::UnExtend(edit) => edit.undo(target),
            Self::Insert(edit) => edit.undo(target),
            Self::UnInsert(edit) => edit.undo(target),
            Self::Resize(edit) => edit.undo(target),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_edit() {
        subtest_compound();
        subtest_extend();
        subtest_unextend();
        subtest_insert();
        subtest_uninsert();
        subtest_resize();
    }

    fn subtest_compound() {
        let mut v = vec![];
        let mut edit = VecEdit::new_compound(vec![
            VecEdit::new_extend(vec![1, 3]),
            VecEdit::new_insert(vec![(0, 0), (2, 2), (4, 4)]),
            VecEdit::new_resize(7, 99),
        ]);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4, 99, 99]);
        edit.undo(&mut v);
        assert_eq!(v, vec![]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4, 99, 99]);
    }

    fn subtest_extend() {
        let mut v = vec![0, 1, 2];
        let mut edit = VecEdit::new_extend(vec![3, 4]);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
        edit.undo(&mut v);
        assert_eq!(v, vec![0, 1, 2]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
    }

    fn subtest_unextend() {
        let mut v = vec![0, 1, 2, 3, 4];
        let mut edit = VecEdit::new_unextend(2);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1, 2]);
        edit.undo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1, 2]);
    }

    fn subtest_insert() {
        let mut v = vec![1, 3];
        let mut edit = VecEdit::new_insert(vec![(0, 0), (2, 2), (4, 4)]);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
        edit.undo(&mut v);
        assert_eq!(v, vec![1, 3]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
    }

    fn subtest_uninsert() {
        let mut v = vec![0, 1, 2, 3, 4];
        let mut edit = VecEdit::new_uninsert(vec![0, 2, 4]);
        edit.edit(&mut v);
        assert_eq!(v, vec![1, 3]);
        edit.undo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
        edit.redo(&mut v);
        assert_eq!(v, vec![1, 3]);
    }

    fn subtest_resize() {
        let mut v = vec![0, 1, 2];
        let mut edit = VecEdit::new_resize(5, 99);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1, 2, 99, 99]);
        edit.undo(&mut v);
        assert_eq!(v, vec![0, 1, 2]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 99, 99]);

        let mut v = vec![0, 1, 2, 3, 4];
        let mut edit = VecEdit::new_resize(2, 99);
        edit.edit(&mut v);
        assert_eq!(v, vec![0, 1]);
        edit.undo(&mut v);
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
        edit.redo(&mut v);
        assert_eq!(v, vec![0, 1]);
    }
}
