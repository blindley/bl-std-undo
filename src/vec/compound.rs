use undo::Edit;

use super::vec_edit::VecEdit;

pub struct CompoundEdit<T> {
    edits: Vec<VecEdit<T>>,
}

impl<T> CompoundEdit<T> {
    pub fn new(edits: Vec<VecEdit<T>>) -> Self {
        Self { edits }
    }
}

impl<T> Edit for CompoundEdit<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        for edit in &mut self.edits {
            edit.edit(target);
        }
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        for edit in self.edits.iter_mut().rev() {
            edit.undo(target);
        }
    }
}
