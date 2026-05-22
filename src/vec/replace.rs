use undo::Edit;

pub struct Replace<T>(Vec<T>);

impl<T> Replace<T> {
    pub fn new(elements: Vec<T>) -> Self {
        Self(elements)
    }
}

impl<T: Clone> Edit for Replace<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        std::mem::swap(&mut self.0, target);
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        std::mem::swap(&mut self.0, target);
    }
}
