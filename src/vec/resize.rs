use undo::Edit;

pub struct Resize<T> {
    new_len: usize,
    old_len: usize,
    value: T,
    elements: Option<Vec<T>>,
}

impl<T> Resize<T> {
    pub fn new(new_len: usize, value: T) -> Self {
        Self {
            new_len,
            old_len: 0,
            value,
            elements: None,
        }
    }
}

impl<T: Clone> Edit for Resize<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        self.old_len = target.len();
        if self.new_len < self.old_len {
            let removed = target.split_off(self.new_len);
            self.elements = Some(removed);
        } else if let Some(elements) = self.elements.take() {
            target.extend(elements);
        } else {
            target.resize(self.new_len, self.value.clone());
        }
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        assert_eq!(self.new_len, target.len());
        if self.old_len < self.new_len {
            let removed = target.split_off(self.old_len);
            self.elements = Some(removed);
        } else if let Some(elements) = self.elements.take() {
            target.extend(elements);
        } else {
            target.resize(self.old_len, self.value.clone());
        }
    }
}
