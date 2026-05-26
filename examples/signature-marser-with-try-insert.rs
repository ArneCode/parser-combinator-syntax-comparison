use marser::{
    capture,
    matcher::{Matcher, MatcherCombinator, many, optional},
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
                'a'..='z',
                many(one_of(('a'..='z', '0'..='9')))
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
                    ",".try_insert_if_missing("missing comma"),
                    whitespace(),
                    bind!(ident(), *args),
                ))
            )),
            ")".try_insert_if_missing("missing closing bracket"),
            whitespace(),
            optional((
                "->",
                whitespace(),
                bind!(ident(), ?return_type)
            ))
        )
        =>  FnSignature { name, args, return_type }
    )
}

fn main() {
    use std::{env, fs, process};

    use marser::error::ParserError;

    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: signature-marser-with-try-insert <file>");
        process::exit(2);
    });
    let source = fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("failed to read '{path}': {e}");
        process::exit(1);
    });

    match fn_signature().parse_str(&source) {
        Ok((_, errors)) => ParserError::eprint_many(&errors, &path, &source),
        Err(err) => err.eprint(&path, &source),
    }
}
