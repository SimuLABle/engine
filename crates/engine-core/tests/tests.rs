use rhai::{Engine, EvalAltResult};

pub fn evaluate(script: &str) -> Result<(), Box<EvalAltResult>> {
    let engine = Engine::new();
    engine.run(script)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_hello_world() {
        let result = evaluate("print!(\"Hello, World!\");");
        assert!(result.is_ok());
    }
}
