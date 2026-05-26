use chumsky::prelude::*;

#[derive(Debug, PartialEq)]
pub struct Roll {
    pub count: u32,
    pub sides: u32,
}

type Err<'src> = extra::Err<Rich<'src, char>>;

pub fn number<'src>() -> impl Parser<'src, &'src str, u32, Err<'src>> {
    text::int(10).map(|s: &str| s.parse::<u32>()).unwrapped()
}

pub fn roll<'src>() -> impl Parser<'src, &'src str, Roll, Err<'src>> {
    number()
        .then_ignore(just('d'))
        .then(number())
        .map(|(count, sides)| Roll { count, sides })
}

fn main() {
    let cases = [
        ("2d6", Roll { count: 2, sides: 6 }),
        (
            "1d20",
            Roll {
                count: 1,
                sides: 20,
            },
        ),
    ];
    for (input, expected) in &cases {
        let got = roll()
            .parse(input)
            .into_result()
            .unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert_eq!(got, *expected, "{input}");
    }
    eprintln!("dice-chumsky: {} ok", cases.len());
}
