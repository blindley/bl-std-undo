use undo::Edit;

pub struct Extend<T> {
    len: usize,
    elements: Option<Vec<T>>,
}

impl<T> Extend<T> {
    pub fn new(elements: Vec<T>) -> Self {
        Self {
            len: elements.len(),
            elements: Some(elements),
        }
    }
}

impl<T> Edit for Extend<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        assert!(self.elements.is_some());
        target.extend(self.elements.take().unwrap());
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        assert!(self.elements.is_none());
        let new_target_len = target.len() - self.len;
        self.elements = Some(target.split_off(new_target_len));
    }
}

pub struct UnExtend<T>(Extend<T>);

impl<T> UnExtend<T> {
    pub fn new(len: usize) -> Self {
        Self(Extend {
            len,
            elements: None,
        })
    }
}

impl<T> Edit for UnExtend<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        self.0.undo(target)
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        self.0.edit(target)
    }
}
