use nom::{IResult, Parser, bytes::complete::tag, character::complete::u32};

#[derive(Debug, PartialEq)]
pub struct Roll {
    pub count: u32,
    pub sides: u32,
}

pub fn roll(input: &str) -> IResult<&str, Roll> {
    (u32, tag("d"), u32)
        .map(|(count, _, sides)| Roll { count, sides })
        .parse(input)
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
        let (rest, got) = roll(input).unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert_eq!(rest, "", "{input}: trailing input: {rest:?}");
        assert_eq!(got, *expected, "{input}");
    }
    eprintln!("dice-nom: {} ok", cases.len());
}
