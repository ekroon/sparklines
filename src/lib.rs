//! The sparklines crate provides a simple way to generate sparklines.

pub use crate::indexer::algorithmic::BuildAlgorithmicIndexer;
pub use crate::indexer::rangemap::BuildRangemapIndexer;
use crate::indexer::{BuildIndexer, Indexer};

mod indexer;

/// Default ticks for create a string sparkline.
/// ```
/// assert_eq!(sparklines::TICKS, ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█']);
/// ```
pub const TICKS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Errors that can occur when constructing a [`StringSpark`].
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Error {
    /// The provided slice of ticks was empty.
    EmptyTicks,
}

/// Sparkline backed by [`BuildAlgorithmicIndexer`].
pub type AlgorithmicSpark<'a> = StringSpark<'a, BuildAlgorithmicIndexer>;

/// Sparkline backed by [`BuildRangemapIndexer`].
pub type RangemapSpark<'a> = StringSpark<'a, BuildRangemapIndexer>;

/// `StringSparkline` is a struct that can be used to create a string sparkline.
pub struct StringSpark<'a, I = BuildAlgorithmicIndexer>
where
    I: BuildIndexer<f64, usize>,
{
    min: Option<f64>,
    max: Option<f64>,
    ticks: &'a [char],
    middle_idx: usize,
    build_indexer: I,
}

impl<'a, I> StringSpark<'a, I>
where
    I: BuildIndexer<f64, usize> + Default,
{
    /// Create a new `SparkLines` instance.
    ///
    /// # Examples
    /// ```
    /// # use sparklines::TICKS;
    ///
    /// let spark: sparklines::StringSpark = sparklines::StringSpark::new(&TICKS).unwrap();
    /// assert_eq!(spark.spark(&[1.0,2.0,3.0]), "▁▅█");
    ///
    /// let spark: sparklines::StringSpark = sparklines::StringSpark::new(&['a','b','c']).unwrap();
    /// assert_eq!(spark.spark(&[1.0,2.0,3.0]), "abc");
    /// ```
    pub fn new(ticks: &'a [char]) -> Result<Self, Error> {
        if ticks.is_empty() {
            return Err(Error::EmptyTicks);
        }
        Ok(Self {
            min: None,
            max: None,
            ticks,
            middle_idx: ticks.len() / 2,
            build_indexer: Default::default(),
        })
    }

    /// Create a new `SparkLines` instance.
    ///
    /// # Examples
    /// ```
    /// # use sparklines::TICKS;
    ///
    /// let spark: sparklines::StringSpark = sparklines::StringSpark::new_with_min_max(&TICKS, 2.0, 3.0).unwrap();
    /// assert_eq!(spark.spark(&[1.0,2.0,3.0,4.0]), "▁▁██");
    ///
    /// let spark: sparklines::StringSpark = sparklines::StringSpark::new_with_min_max(&TICKS, 1.0, 3.0).unwrap();
    /// assert_eq!(spark.spark(&[0.0,2.0,300.0]), "▁▅█");
    /// ```
    pub fn new_with_min_max(ticks: &'a [char], min: f64, max: f64) -> Result<Self, Error> {
        if ticks.is_empty() {
            return Err(Error::EmptyTicks);
        }
        Ok(Self {
            min: Some(min),
            max: Some(max),
            ticks,
            middle_idx: ticks.len() / 2,
            build_indexer: Default::default(),
        })
    }

    /// Return an iterator yielding the sparkline characters for `data`.
    ///
    /// # Example
    /// ```
    /// let spark: sparklines::StringSpark = sparklines::StringSpark::new(&sparklines::TICKS).unwrap();
    /// let chars: Vec<char> = spark.spark_iter(&[1.0, 2.0, 3.0]).collect();
    /// assert_eq!(chars, vec!['▁', '▅', '█']);
    /// ```
    pub fn spark_iter<'b>(&'b self, data: &'b [f64]) -> SparkIter<'a, 'b, I::Indexer> {
        let mut min: Option<&f64> = self.min.as_ref();
        let mut max: Option<&f64> = self.max.as_ref();
        if min.is_none() || max.is_none() {
            for v in data {
                if v.is_nan() {
                    continue;
                }
                if let Some(m) = min {
                    if v < m {
                        min = Some(v);
                    }
                } else {
                    min = Some(v);
                }
                if let Some(m) = max {
                    if v > m {
                        max = Some(v);
                    }
                } else {
                    max = Some(v);
                }
            }
        }
        let mode = match (min, max) {
            (Some(min), Some(max)) if min.eq(max) => SparkIterMode::Constant(self.ticks[self.middle_idx]),
            (Some(min), Some(max)) => {
                SparkIterMode::Indexed(self.build_indexer.build_indexer(*min, *max, self.ticks))
            }
            _ => SparkIterMode::Empty,
        };
        SparkIter {
            data: data.iter(),
            ticks: self.ticks,
            mode,
        }
    }

    /// Convert a slice of `f64` values into a String representing a sparkline.
    ///
    /// # Example
    /// ```
    /// let spark: sparklines::StringSpark = sparklines::StringSpark::new(&sparklines::TICKS).unwrap();
    /// assert_eq!(spark.spark(&[1.0,2.0,3.0]), "▁▅█");
    /// ```
    pub fn spark(&self, data: &[f64]) -> String {
        self.spark_iter(data).collect()
    }
}

enum SparkIterMode<X> {
    Empty,
    Constant(char),
    Indexed(X),
}

/// Iterator yielding sparkline characters produced by [`StringSpark::spark_iter`].
pub struct SparkIter<'a, 'b, X>
where
    X: Indexer<f64, usize>,
{
    data: std::slice::Iter<'b, f64>,
    ticks: &'a [char],
    mode: SparkIterMode<X>,
}

impl<'a, 'b, X> Iterator for SparkIter<'a, 'b, X>
where
    X: Indexer<f64, usize>,
{
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        match &self.mode {
            SparkIterMode::Empty => None,
            SparkIterMode::Constant(ch) => self.data.next().map(|_| *ch),
            SparkIterMode::Indexed(indexer) => {
                for &v in self.data.by_ref() {
                    if !v.is_nan() {
                        return Some(self.ticks[indexer.index(v)]);
                    }
                }
                None
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.mode {
            SparkIterMode::Empty => (0, Some(0)),
            SparkIterMode::Constant(_) => {
                let len = self.data.len();
                (len, Some(len))
            }
            SparkIterMode::Indexed(_) => (0, Some(self.data.len())),
        }
    }
}

impl<'a> StringSpark<'a> {
    /// Construct a `StringSpark` using the built-in ticks and the default
    /// algorithmic indexer.
    pub fn default() -> Self {
        Self::new(&TICKS).expect("default ticks are not empty")
    }
}

impl<'a, I> Default for StringSpark<'a, I>
where
    I: BuildIndexer<f64, usize> + Default,
{
    fn default() -> Self {
        Self::new(&TICKS).expect("default ticks are not empty")
    }
}

/// Converts a slice of `f64` to a `String` representing a sparkline .
///
/// # Example
/// ```
/// # use sparklines::spark;
/// assert_eq!(spark(&[1.0,2.0,3.0]), "▁▅█");
/// ```
pub fn spark(data: &[f64]) -> String {
    StringSpark::default().spark(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0] => "▁▁▂▂▃▃▄▄▅▅▆▆▇▇██")]
    #[test_case(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0] => "▁▂▃▄▅▆▇█")]
    #[test_case(&[1.0, 1.0, 1.0, 1.0] => "▅▅▅▅")]
    #[test_case(&[1.0 ] => "▅")]
    #[test_case(&[] => "")]
    fn test_spark(data: &[f64]) -> String {
        let spark = AlgorithmicSpark::new(&TICKS).unwrap();
        spark.spark(data)
    }

    #[test]
    fn test_default() {
        let spark = AlgorithmicSpark::default();
        assert_eq!(spark.spark(&[1.0, 2.0, 3.0]), "▁▅█");
    }

    #[test]
    fn test_rangemap_indexer() {
        let spark = RangemapSpark::default();
        assert_eq!(spark.spark(&[1.0, 2.0, 3.0]), "▁▄█");
    }

    #[test]
    fn test_stringspark() {
        let spark = StringSpark::default();
        assert_eq!(spark.spark(&[f64::NAN, 1.0, 2.0, f64::NAN, 3.0]), "▁▅█");
    }

    #[test]
    fn test_non_default() {
        let spark = AlgorithmicSpark::new(&['a', 'b', 'c']).unwrap();
        assert_eq!(spark.spark(&[1.0, 2.0, 3.0]), "abc");
    }

    #[test]
    fn test_nan() {
        let spark = AlgorithmicSpark::default();
        assert_eq!(spark.spark(&[f64::NAN, 1.0, 2.0, f64::NAN, 3.0]), "▁▅█");
    }

    #[ignore]
    #[test]
    fn test_infinite() {
        let spark = AlgorithmicSpark::default();
        assert_eq!(
            spark.spark(&[f64::NEG_INFINITY, 0.0, f64::INFINITY,]),
            "▁▅█"
        );
    }

    #[test]
    fn test_spark_fn() {
        assert_eq!(spark(&[1.0, 2.0, 3.0]), "▁▅█");
    }

    #[test]
    fn test_empty_ticks() {
        assert!(AlgorithmicSpark::new(&[]).is_err());
        assert!(AlgorithmicSpark::new_with_min_max(&[], 0.0, 1.0).is_err());
    }
}
