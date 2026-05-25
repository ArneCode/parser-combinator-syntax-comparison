use marser::{
    capture,
    matcher::{Matcher, many, one_or_more, optional},
    one_of::one_of,
    parser::Parser,
};

#[derive(Debug, PartialEq)]
pub struct FnSignature<'src> {
    pub name: &'src str,
    pub args: Vec<&'src str>,
    pub return_type: Option<&'src str>,
}

pub fn ident<'src>() -> impl Parser<'src, &'src str, Output = &'src str> {
    capture!((
        bind_slice!(
            (
                one_or_more(one_of(('a'..='z', 'A'..='Z', '_'))),
                many(one_of(('a'..='z', 'A'..='Z', '0'..='9', '_')))
            ),
            slice as &'src str
        ),
        whitespace()
        )
        => slice
    )
}

pub fn whitespace<'src, MRes>() -> impl Matcher<'src, &'src str, MRes> {
    many(one_of((' ', '\t', '\n', '\r')))
}

pub fn fn_signature<'src>() -> impl Parser<'src, &'src str, Output = FnSignature<'src>> {
    capture!(
        (
            "fn",
            whitespace(),
            bind!(ident(), name),
            "(",
            whitespace(),
            optional((
                bind!(ident(), *args),
                many((
                    ",",
                    whitespace(),
                    bind!(ident(), *args),
                ))
            )),
            ")",
            whitespace(),
            optional((
                "->",
                whitespace(),
                bind!(ident(), ?return_type)
            ))
        )
        =>
            FnSignature { name, args, return_type }
    )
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
        let (got, errors) = fn_signature()
            .parse_str(input)
            .unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert!(errors.is_empty(), "{input}: {} recoverable error(s)", errors.len());
        assert_eq!(&got, expected, "{input}");
    }
    eprintln!("signature-marser: {} ok", cases.len());
}
