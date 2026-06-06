/*
 *  Copyright (c) 2021 Works Applications Co., Ltd.
 *
 *  Licensed under the Apache License, Version 2.0 (the "License");
 *  you may not use this file except in compliance with the License.
 *  You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 *   Unless required by applicable law or agreed to in writing, software
 *  distributed under the License is distributed on an "AS IS" BASIS,
 *  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 *  See the License for the specific language governing permissions and
 *  limitations under the License.
 */

use crate::dic::grammar::Grammar;
use crate::util::fxhash::FxBuildHasher;
use std::collections::HashSet;

#[derive(Clone)]
pub struct PosMatcher {
    ids: HashSet<u16, FxBuildHasher>,
}

impl PosMatcher {
    pub fn new<I: IntoIterator<Item = u16>>(pos: I) -> Self {
        let iter = pos.into_iter();
        let (min_size, max_size) = iter.size_hint();
        let size = max_size.unwrap_or(min_size);
        let mut ids = HashSet::with_capacity_and_hasher(size, FxBuildHasher::default());
        ids.extend(iter);
        Self { ids }
    }

    /// Creates a `PosMatcher` by filtering the grammar's POS list with a predicate.
    ///
    /// Each POS is represented as a `&[String]` slice of length 6 (the POS depth).
    /// The predicate should return `true` for POS entries that should be matched.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Match all nouns (名詞)
    /// let matcher = PosMatcher::from_grammar_with(dictionary.grammar(), |pos| pos[0] == "名詞");
    /// ```
    pub fn from_grammar_with<F>(grammar: &Grammar, predicate: F) -> Self
    where
        F: Fn(&[String]) -> bool,
    {
        let ids = grammar
            .pos_list
            .iter()
            .enumerate()
            .filter(|(_, pos)| predicate(pos.as_slice()))
            .map(|(id, _)| id as u16);
        Self::new(ids)
    }

    #[inline]
    pub fn matches_id(&self, pos_id: u16) -> bool {
        self.ids.contains(&pos_id)
    }

    pub fn num_entries(&self) -> usize {
        self.ids.len()
    }

    pub fn entries(&self) -> impl Iterator<Item = u16> + '_ {
        self.ids.iter().cloned()
    }

    pub fn union(&self, other: &PosMatcher) -> PosMatcher {
        let mut ids = self.ids.clone();
        ids.extend(other.ids.iter());
        PosMatcher { ids }
    }

    pub fn intersection(&self, other: &PosMatcher) -> PosMatcher {
        let mut ids = self.ids.clone();
        ids.retain(|id| other.ids.contains(id));
        PosMatcher { ids }
    }

    pub fn difference(&self, other: &PosMatcher) -> PosMatcher {
        let mut ids = self.ids.clone();
        ids.retain(|id| !other.ids.contains(id));
        PosMatcher { ids }
    }
}
