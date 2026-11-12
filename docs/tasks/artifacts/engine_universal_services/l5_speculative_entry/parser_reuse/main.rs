// ENGINE-UNIVERSAL-SERVICES.126: what a second whole parse on ONE generated parser reads. Built and run by run.sh.
#[allow(unused_imports)]
use pgen::ast_pipeline;

#[allow(warnings)]
mod generated {
    include!(concat!(env!("PARSER_REUSE_PROBE_DIR"), "/reuse_parser.rs"));
}

fn main() {
    for input in ["ab", "a(b"] {
        let arena = pgen::NodeArena::new();
        let mut parser = generated::ReuseParser::new(input, &arena, Box::new(pgen::NoOpLogger));
        for round in 1..=2 {
            let before = parser.position();
            let result = parser.parse_full().map(|node| (node.span.start, node.span.end)).map_err(|err| err.to_string());
            println!(
                "PARSER-REUSE: input={input:?} parse_full #{round}: cursor {before} -> {} result={result:?} furthest={}",
                parser.position(),
                parser.furthest_position()
            );
        }
        let fresh_arena = pgen::NodeArena::new();
        let mut fresh = generated::ReuseParser::new(input, &fresh_arena, Box::new(pgen::NoOpLogger));
        let result = fresh.parse_full().map(|node| (node.span.start, node.span.end)).map_err(|err| err.to_string());
        println!("PARSER-REUSE: input={input:?} a fresh parser: result={result:?}");
    }
}
