use nom::{
    IResult, Parser,
    bytes::complete::{tag, take_while},
    character::complete::{char, multispace0, satisfy},
    combinator::{opt, recognize},
    error::Error,
    multi::separated_list0,
    sequence::{delimited, preceded},
};

#[derive(Debug, PartialEq)]
pub struct FnSignature<'src> {
    pub name: &'src str,
    pub args: Vec<&'src str>,
    pub return_type: Option<&'src str>,
}

fn ws<'a, O>(
    parser: impl Parser<&'a str, Output = O, Error = Error<&'a str>>,
) -> impl Parser<&'a str, Output = O, Error = Error<&'a str>> {
    delimited(multispace0, parser, multispace0)
}

fn ident(input: &str) -> IResult<&str, &str> {
    recognize((
        satisfy(|c: char| c.is_ascii_alphabetic()),
        take_while(|c: char| c.is_ascii_alphanumeric()),
    ))
    .parse(input)
}

pub fn fn_signature(input: &str) -> IResult<&str, FnSignature<'_>> {
    (
        preceded(ws(tag("fn")), ws(ident)),
        delimited(
            ws(char('(')),
            separated_list0(ws(char(',')), ws(ident)),
            ws(char(')')),
        ),
        opt(preceded(ws(tag("->")), ident)),
    )
        .map(|(name, args, return_type)| FnSignature {
            name,
            args,
            return_type,
        })
        .parse(input)
}

fn main() {
    let cases = [
        (
            "fn foo()",
            FnSignature {
                name: "foo",
                args: vec![],
                return_type: None,
            },
        ),
        (
            "fn foo( a , b )",
            FnSignature {
                name: "foo",
                args: vec!["a", "b"],
                return_type: None,
            },
        ),
        (
            "fn bar ( x , y ) -> z",
            FnSignature {
                name: "bar",
                args: vec!["x", "y"],
                return_type: Some("z"),
            },
        ),
    ];
    for (input, expected) in &cases {
        let (rest, got) = fn_signature(input).unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert_eq!(rest, "", "{input}: trailing input: {rest:?}");
        assert_eq!(&got, expected, "{input}");
    }
    eprintln!("signature-nom: {} ok", cases.len());
}
