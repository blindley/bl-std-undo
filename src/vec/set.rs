use undo::Edit;

pub struct Set<T> {
    index: usize,
    value: T,
}

impl<T> Set<T> {
    pub fn new(index: usize, value: T) -> Self {
        Self { index, value }
    }
}

impl<T> Edit for Set<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        std::mem::swap(&mut self.value, &mut target[self.index]);
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        std::mem::swap(&mut self.value, &mut target[self.index]);
    }
}

pub struct Swap<T> {
    indices: [usize; 2],
    _marker: std::marker::PhantomData<T>,
}

impl<T> Swap<T> {
    pub fn new(index0: usize, index1: usize) -> Self {
        Self {
            indices: [index0, index1],
            _marker: Default::default(),
        }
    }
}

impl<T> Edit for Swap<T> {
    type Target = Vec<T>;
    type Output = ();

    fn edit(&mut self, target: &mut Self::Target) -> Self::Output {
        target.swap(self.indices[0], self.indices[1]);
    }

    fn undo(&mut self, target: &mut Self::Target) -> Self::Output {
        target.swap(self.indices[0], self.indices[1]);
    }
}
