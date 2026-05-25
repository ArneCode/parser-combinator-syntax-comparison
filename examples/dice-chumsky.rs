use chumsky::prelude::*;

#[derive(Debug, PartialEq)]
pub struct Roll {
    pub count: u32,
    pub sides: u32,
}

// 1. Idiomatic integer parsing using text primitives
pub fn number<'src>() -> impl Parser<'src, &'src str, u32, extra::Err<Rich<'src, char>>> + Clone {
    text::int(10).map(|s: &str| s.parse::<u32>().expect("matched only digits"))
}

// 2. Clear sequential composition without tuple hell
pub fn roll<'src>() -> impl Parser<'src, &'src str, Roll, extra::Err<Rich<'src, char>>> + Clone {
    number()
        .then_ignore(just('d')) // Matches 'd' but cleanly drops it from the output
        .then(number()) // Combines into a simple (count, sides) tuple
        .map(|(count, sides)| Roll { count, sides })
}

fn main() {
    let cases = [("2d6", Roll { count: 2, sides: 6 }), ("1d20", Roll { count: 1, sides: 20 })];
    for (input, expected) in &cases {
        let got = roll()
            .parse(input)
            .into_result()
            .unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert_eq!(got, *expected, "{input}");
    }
    eprintln!("dice-chumsky: {} ok", cases.len());
}
