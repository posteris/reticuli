use crate::common::word::Word;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bitset {
    words: Vec<Word>,
    len: usize,
}

impl Bitset {
    #[inline]
    pub fn new(len: usize) -> Self {
        let words = vec![Word::EMPTY; Word::count(len)];
        Self { words, len }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|word| word.is_empty())
    }

    #[inline]
    pub fn count_ones(&self) -> usize {
        self.words.iter().map(|word| word.count_ones()).sum()
    }

    #[inline]
    pub fn contains(&self, index: usize) -> bool {
        index < self.len && self.words[Word::index(index)].contains(Word::offset(index))
    }

    #[inline]
    pub fn set_bit(&mut self, index: usize) -> bool {
        if index >= self.len {
            return false;
        }

        self.words[Word::index(index)].insert(Word::offset(index));
        true
    }

    #[inline]
    pub fn clear_bit(&mut self, index: usize) -> bool {
        if index >= self.len {
            return false;
        }

        self.words[Word::index(index)].remove(Word::offset(index));
        true
    }

    #[inline]
    pub fn set_range(&mut self, start: usize, end: usize) {
        let end = end.min(self.len);
        if start >= end {
            return;
        }

        let first = Word::index(start);
        let last = Word::index(end - 1);

        if first == last {
            let mask = Word::mask_from(Word::offset(start))
                .intersection(Word::mask_through(Word::offset(end - 1)));
            self.words[first] = self.words[first].union(mask);
            return;
        }

        self.words[first] = self.words[first].union(Word::mask_from(Word::offset(start)));
        self.words[first + 1..last].fill(Word::FULL);
        self.words[last] = self.words[last].union(Word::mask_through(Word::offset(end - 1)));
    }

    #[inline]
    pub fn clear_range(&mut self, start: usize, end: usize) {
        let end = end.min(self.len);
        if start >= end {
            return;
        }

        let first = Word::index(start);
        let last = Word::index(end - 1);

        if first == last {
            let mask = Word::mask_from(Word::offset(start))
                .intersection(Word::mask_through(Word::offset(end - 1)));
            self.words[first] = self.words[first].difference(mask);
            return;
        }

        self.words[first] = self.words[first].difference(Word::mask_from(Word::offset(start)));
        self.words[first + 1..last].fill(Word::EMPTY);
        self.words[last] = self.words[last].difference(Word::mask_through(Word::offset(end - 1)));
    }

    #[inline]
    pub fn set_all(&mut self) {
        self.set_range(0, self.len);
    }

    #[inline]
    pub fn clear_all(&mut self) {
        self.words.fill(Word::EMPTY);
    }

    #[inline]
    pub fn resize(&mut self, len: usize) {
        self.words.resize(Word::count(len), Word::EMPTY);
        self.len = len;
        self.mask_last_word();
    }

    #[inline]
    pub fn iter_ones(&self) -> impl Iterator<Item = usize> + '_ {
        self.words
            .iter()
            .enumerate()
            .flat_map(|(index, &word)| word.iter_set_bits(index * Word::BITS))
    }

    #[inline]
    pub fn iter_ones_range(&self, start: usize, end: usize) -> impl Iterator<Item = usize> + '_ {
        let end = end.min(self.len);
        let start = start.min(end);

        let (first, last, words): (usize, usize, &[Word]) = if start >= end {
            (0, 0, &[])
        } else {
            let first = Word::index(start);
            let last = Word::index(end - 1);
            (first, last, &self.words[first..=last])
        };

        let last_bit = end.saturating_sub(1);

        words.iter().enumerate().flat_map(move |(index, &word)| {
            let word_index = first + index;
            let mut word = word;

            if word_index == first {
                word = word.difference(Word::mask_below(Word::offset(start)));
            }

            if word_index == last {
                word = word.intersection(Word::mask_through(Word::offset(last_bit)));
            }

            word.iter_set_bits(word_index * Word::BITS)
        })
    }

    #[inline]
    pub fn union_with(&mut self, other: &Self) {
        debug_assert_eq!(self.len, other.len);

        for (word, other) in self.words.iter_mut().zip(&other.words) {
            *word = word.union(*other);
        }
    }

    #[inline]
    pub fn intersection_with(&mut self, other: &Self) {
        debug_assert_eq!(self.len, other.len);

        for (word, other) in self.words.iter_mut().zip(&other.words) {
            *word = word.intersection(*other);
        }
    }

    #[inline]
    pub fn difference_with(&mut self, other: &Self) {
        debug_assert_eq!(self.len, other.len);

        for (word, other) in self.words.iter_mut().zip(&other.words) {
            *word = word.difference(*other);
        }
    }

    #[inline]
    pub fn is_subset_of(&self, other: &Self) -> bool {
        debug_assert_eq!(self.len, other.len);

        self.words
            .iter()
            .zip(&other.words)
            .all(|(&word, &other)| word.difference(other).is_empty())
    }

    #[inline]
    fn mask_last_word(&mut self) {
        let Some(word) = self.words.last_mut() else {
            return;
        };

        let valid = Word::offset(self.len);
        if valid != 0 {
            *word = word.intersection(Word::mask_below(valid));
        }
    }
}
