use nom::{
    IResult, Parser,
    bytes::complete::{tag, take_while},
    character::{
        char,
        complete::{multispace0, satisfy},
    },
    combinator::{opt, recognize},
    multi::separated_list0,
    sequence::{delimited, preceded, terminated},
};

#[derive(Debug, PartialEq)]
pub struct FnSignature<'src> {
    pub name: &'src str,
    pub args: Vec<&'src str>,
    pub return_type: Option<&'src str>,
}

fn ws<'a, O, P>(inner: P) -> impl Parser<&'a str, Output = O, Error = nom::error::Error<&'a str>>
where
    P: Parser<&'a str, Output = O, Error = nom::error::Error<&'a str>>,
{
    terminated(inner, multispace0)
}

fn ident(input: &str) -> IResult<&str, &str> {
    recognize((
        satisfy(|c: char| c.is_ascii_alphabetic() || c == '_'),
        take_while(|c: char| c.is_ascii_alphanumeric() || c == '_'),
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
        opt(preceded(ws(tag("->")), ws(ident))),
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
            "fn foo(a, b) -> Ret",
            FnSignature {
                name: "foo",
                args: vec!["a", "b"],
                return_type: Some("Ret"),
            },
        ),
        (
            "fn  bar  (  x  ,  y  )  ->  z",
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
