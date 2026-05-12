use std::iter::Iterator;

/// custom iterator that exemplifies the abstract iterator trait
/// mathematical formulation:
///     next: S -> Option(T)
struct Counter {
    count: usize,
    max: usize,
}

impl Counter {
    /// Create a new Counter with a given maximum value
    fn new(max: usize) -> Self {
        Counter { count: 0, max }
    }
}

impl Iterator for Counter {
    type Item = usize;

    /// The 'next' method embodies the mathematical function:
    ///     next: S -> Option(T)
    /// where S is the internal state (here, 'count') and T is the current value
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            let current = self.count;
            self.count += 1;
            Some(current)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let f = |x: usize| {
            x * x
        };
        let g = | x: usize | {
            x + 1
        };

        let h = |x: usize| {
            g(f(x))
        };

        let counter = Counter::new(10);

        let pipeline_result: usize = counter.map(|x| {
            h(x)
        })
            .filter(|&x| x % 2 == 0)
            .fold(0, |acc, x| acc + x);

        println!("Result of iterator pipeline (sum of even h(x) values: {}", pipeline_result);

        assert_eq!(pipeline_result, 170);

        let counter2 = Counter::new(20);
        if let Some(x) = counter2.map(|x| h(x))
            .find(|&x| x % 2 == 0 && x > 50) {
            println!("Found an even number greater than 50: {}", x);
        } else {
            println!("No even number greater than 50 found");
        }

    }
}