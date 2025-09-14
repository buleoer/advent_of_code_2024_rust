use std::marker::PhantomData;


// Iterator that skips a particular item
// see https://janmr.com/blog/2021/01/rust-and-iterator-adapters/



// See https://stackoverflow.com/questions/49229332/should-trait-bounds-be-duplicated-in-struct-and-impl
pub struct SkipItem<I, T> {
    iter: I,
    skip: usize,
    current: usize,
    skipped: bool,
    phantom: PhantomData<T>,
}

impl<I, T> SkipItem<I, T> {
    pub fn new (iter: I, skip: usize) -> Self {
        Self {
            iter,
            skip,
            current: 0,
            skipped: false,
            phantom: PhantomData,
        }
    }
}

impl <I: Iterator<Item = T>, T> Iterator for SkipItem<I, T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        let mut item = self.iter.next();
        if !self.skipped {
            if self.current == self.skip {
                item =  self.iter.next();
                self.skipped = true;
            }
            self.current += 1;
        }
        item
    }
}

pub trait SkipItemIterator<T>: Iterator<Item = T> + Sized {
    fn skip_item(self, skip: usize) -> SkipItem<Self, T> {
        SkipItem::new(self, skip)
    }
}

impl <T, I: Iterator<Item = T>> SkipItemIterator<T> for I {}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skip_iterator() {
        assert_eq!(
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
                .iter()
                .skip_item(3)
                .collect::<Vec<_>>(),
            vec![&1, &2, &3, &5, &6, &7, &8, &9, &10]
        );
        assert_eq!(
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
                .into_iter()
                .skip_item(0)
                .collect::<Vec<_>>(),
                vec![2, 3, 4, 5, 6, 7, 8, 9, 10]
        );
        assert_eq!(
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
                .into_iter()
                .skip_item(9)
                .collect::<Vec<_>>(),
                vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
        assert_eq!(
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
                .into_iter()
                .skip_item(10)
                .collect::<Vec<_>>(),
                vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        );
        assert_eq!(
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
                .into_iter()
                .skip_item(20)
                .collect::<Vec<_>>(),
                vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        );
    }

    #[test]
    fn test_skip_iterator_empty_before() {
        let vin: Vec<i32> = Vec::new();
        assert_eq!(
            vin.iter().skip_item(0).collect::<Vec<_>>().len(),
            0
        );
        assert_eq!(
            vin.iter().skip_item(5).collect::<Vec<_>>().len(),
            0
        );
    }

    #[test]
    fn test_skip_iterator_empty_after() {
        let vin = vec![1];
        assert_eq!(
            vin.iter().skip_item(0).collect::<Vec<_>>().len(),
            0
        );
    }
}

