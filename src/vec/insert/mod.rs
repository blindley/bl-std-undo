mod insert;
pub use insert::{insert_multi, remove_multi};

use undo::Edit;

pub struct Insert<T> {
    insertions: Option<Vec<(usize, T)>>,
    removals: Option<Vec<usize>>,
}

impl<T> Insert<T> {
    pub fn new(insertions: Vec<(usize, T)>) -> Self {
        Self {
            insertions: Some(insertions),
            removals: None,
        }
    }
}

impl<T> Edit for Insert<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        assert!(self.removals.is_none());
        let insertions = self.insertions.take().unwrap();
        let removals = insertions.iter().map(|(i, _)| *i).collect();
        self.removals = Some(removals);
        insert_multi(target, insertions).unwrap();
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        assert!(self.insertions.is_none());
        let removals = self.removals.take().unwrap();
        let removed = remove_multi(target, &removals).unwrap();
        let insertions = removals.into_iter().zip(removed).collect();
        self.insertions = Some(insertions);
    }
}

pub struct UnInsert<T>(Insert<T>);

impl<T> UnInsert<T> {
    pub fn new(removals: Vec<usize>) -> Self {
        Self(Insert {
            insertions: None,
            removals: Some(removals),
        })
    }
}

impl<T> Edit for UnInsert<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        self.0.undo(target)
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        self.0.edit(target)
    }
}
