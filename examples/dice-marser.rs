use marser::capture;
use marser::matcher::one_or_more;
use marser::parser::Parser;

// the struct we want to parse into
#[derive(Debug, PartialEq)]
struct Roll {
    count: u32,
    sides: u32,
}

// A parser that can parse a number
fn number<'src>() -> impl Parser<'src, &'src str, Output = u32> {
    // capture defines a parser. It consists of a matcher (the part before `=>`)
    // and a Rust expression that builds the output value (the part after `=>`).
    capture!(
        bind_slice!( // bind_slice! stores the matched part of the input inside a variable
            one_or_more('0'..='9'), // matches any sequence of digits
            number_slice as &'src str // the matched digits are available as `number_slice` of type `&'src str`
        )
        => // we can then define how to build the output value from the bound variables
            number_slice // we use the captured slice of digits
                .parse() // and parse it into a u32
                .unwrap()
    )
}

// A parser that can parse a roll like `2d6`
fn roll<'src>() -> impl Parser<'src, &'src str, Output = Roll> {
    // we again define a parser with capture!, this time for the whole roll
    capture!(
        ( // we define a sequence by putting multiple matchers in a tuple
          // they are matched one after another
            bind!(number(), count), // first we expect a number. We use bind! to store its value in `count`
            'd', // then we expect the literal character 'd'
            bind!(number(), sides) // then we expect another number, which we store in `sides`
        )
        => // finally we define how to build the output value from the bound variables
            Roll { count, sides }
    )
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
        let (got, errors) = roll()
            .parse_str(input)
            .unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert!(
            errors.is_empty(),
            "{input}: {} recoverable error(s)",
            errors.len()
        );
        assert_eq!(got, *expected, "{input}");
    }
    eprintln!("dice-marser: {} ok", cases.len());
}
