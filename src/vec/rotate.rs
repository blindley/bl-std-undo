use undo::Edit;

pub struct RotateLeft<T> {
    range: std::ops::Range<usize>,
    mid: usize,
    _marker: std::marker::PhantomData<T>,
}

impl<T> RotateLeft<T> {
    pub fn new(range: std::ops::Range<usize>, mid: usize) -> Self {
        Self {
            range,
            mid,
            _marker: Default::default(),
        }
    }
}

impl<T> Edit for RotateLeft<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        target[self.range.clone()].rotate_left(self.mid);
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        target[self.range.clone()].rotate_right(self.mid);
    }
}

pub struct RotateRight<T> {
    range: std::ops::Range<usize>,
    mid: usize,
    _marker: std::marker::PhantomData<T>,
}

impl<T> RotateRight<T> {
    pub fn new(range: std::ops::Range<usize>, mid: usize) -> Self {
        Self {
            range,
            mid,
            _marker: Default::default(),
        }
    }
}

impl<T> Edit for RotateRight<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        target[self.range.clone()].rotate_right(self.mid);
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        target[self.range.clone()].rotate_left(self.mid);
    }
}
