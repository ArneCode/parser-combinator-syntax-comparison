use chumsky::prelude::*;

#[derive(Debug, PartialEq)]
pub struct FnSignature<'src> {
    pub name: &'src str,
    pub args: Vec<&'src str>,
    pub return_type: Option<&'src str>,
}

pub fn fn_signature<'src>()
-> impl Parser<'src, &'src str, FnSignature<'src>, extra::Err<Rich<'src, char>>> {
    let ident = text::ident().to_slice().padded();

    let args = ident
        .separated_by(just(',').padded())
        .collect::<Vec<_>>()
        .delimited_by(just('(').padded(), just(')').padded());

    let return_type = just("->").padded().ignore_then(ident).or_not();

    just("fn")
        .padded()
        .ignore_then(ident)
        .then(args)
        .then(return_type)
        .map(|((name, args), return_type)| FnSignature {
            name,
            args,
            return_type,
        })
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
        let got = fn_signature()
            .parse(input)
            .into_result()
            .unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert_eq!(&got, expected, "{input}");
    }
    eprintln!("signature-chumsky: {} ok", cases.len());
}
