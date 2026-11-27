// Made in discord.gg/codeshare · astra-dev.com.tr
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
}

fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let txt: String = chars[start..i].iter().collect();
            out.push(Tok::Num(txt.parse().map_err(|_| format!("bad number '{txt}'"))?));
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(Tok::Ident(chars[start..i].iter().collect()));
        } else if "+-*/%^=".contains(c) {
            out.push(Tok::Op(c));
            i += 1;
        } else if c == '(' {
            out.push(Tok::LParen);
            i += 1;
        } else if c == ')' {
            out.push(Tok::RParen);
            i += 1;
        } else {
            return Err(format!("unexpected character '{c}'"));
        }
    }
    Ok(out)
}

pub struct Calc {
    vars: HashMap<String, f64>,
}

struct P<'a> {
    t: &'a [Tok],
    pos: usize,
    vars: &'a HashMap<String, f64>,
}

impl<'a> P<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    // expr := term (('+'|'-') term)*
    fn expr(&mut self) -> Result<f64, String> {
        let mut v = self.term()?;
        while let Some(Tok::Op(op @ ('+' | '-'))) = self.peek().cloned() {
            self.pos += 1;
            let r = self.term()?;
            v = if op == '+' { v + r } else { v - r };
        }
        Ok(v)
    }

    // term := unary (('*'|'/'|'%') unary)*
    fn term(&mut self) -> Result<f64, String> {
        let mut v = self.unary()?;
        while let Some(Tok::Op(op @ ('*' | '/' | '%'))) = self.peek().cloned() {
            self.pos += 1;
            let r = self.unary()?;
            if (op == '/' || op == '%') && r == 0.0 {
                return Err("division by zero".into());
            }
            v = match op {
                '*' => v * r,
                '/' => v / r,
                _ => v % r,
            };
        }
        Ok(v)
    }

    // unary := '-' unary | power
    fn unary(&mut self) -> Result<f64, String> {
        if let Some(Tok::Op('-')) = self.peek() {
            self.pos += 1;
            return Ok(-self.unary()?);
        }
        self.power()
    }

    // power := atom ('^' unary)?   (right associative)
    fn power(&mut self) -> Result<f64, String> {
        let base = self.atom()?;
        if let Some(Tok::Op('^')) = self.peek() {
            self.pos += 1;
            return Ok(base.powf(self.unary()?));
        }
        Ok(base)
    }

    fn atom(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(n),
            Some(Tok::LParen) => {
                let v = self.expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(v),
                    _ => Err("missing ')'".into()),
                }
            }
            Some(Tok::Ident(name)) => {
                if let Some(Tok::LParen) = self.peek() {
                    self.pos += 1;
                    let arg = self.expr()?;
                    if self.next() != Some(Tok::RParen) {
                        return Err("missing ')'".into());
                    }
                    return apply(&name, arg);
                }
                match name.as_str() {
                    "pi" => Ok(std::f64::consts::PI),
                    "e" => Ok(std::f64::consts::E),
                    _ => self.vars.get(&name).copied().ok_or(format!("unknown variable '{name}'")),
                }
            }
            Some(t) => Err(format!("unexpected token {t:?}")),
            None => Err("unexpected end of input".into()),
        }
    }
}

fn apply(f: &str, x: f64) -> Result<f64, String> {
    Ok(match f {
        "sqrt" => x.sqrt(),
        "abs" => x.abs(),
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "ln" => x.ln(),
        "log" => x.log10(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        "round" => x.round(),
        _ => return Err(format!("unknown function '{f}'")),
    })
}

impl Calc {
    pub fn new() -> Self {
        Calc { vars: HashMap::new() }
    }

    /// Evaluates a line. Returns Some(value) for expressions, None for assignments.
    pub fn eval_line(&mut self, line: &str) -> Result<Option<f64>, String> {
        let toks = lex(line)?;
        let (target, body) = match (toks.first(), toks.get(1)) {
            (Some(Tok::Ident(n)), Some(Tok::Op('='))) => (Some(n.clone()), &toks[2..]),
            _ => (None, &toks[..]),
        };
        let mut p = P { t: body, pos: 0, vars: &self.vars };
        let v = p.expr()?;
        if p.pos != body.len() {
            return Err("unexpected trailing input".into());
        }
        self.vars.insert("ans".into(), v);
        match target {
            Some(name) => {
                self.vars.insert(name, v);
                Ok(None)
            }
            None => Ok(Some(v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(s: &str) -> f64 {
        Calc::new().eval_line(s).unwrap().unwrap()
    }

    #[test]
    fn precedence() {
        assert_eq!(ev("2 + 3 * 4"), 14.0);
        assert_eq!(ev("(2 + 3) * 4"), 20.0);
        assert_eq!(ev("2 ^ 3 ^ 2"), 512.0);
        assert_eq!(ev("-2 ^ 2"), -4.0);
    }

    #[test]
    fn variables() {
        let mut c = Calc::new();
        c.eval_line("x = 10").unwrap();
        assert_eq!(c.eval_line("x * 2").unwrap(), Some(20.0));
        assert_eq!(c.eval_line("ans + 1").unwrap(), Some(21.0));
    }

    #[test]
    fn errors() {
        assert!(Calc::new().eval_line("1 / 0").is_err());
        assert!(Calc::new().eval_line("(1 + 2").is_err());
    }
}
