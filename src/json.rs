//! JSON mínimo (só stdlib): parser genérico + escape de strings.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn analisar_json(entrada: &str) -> Result<Valor, String> {
    let bytes: Vec<char> = entrada.chars().collect();
    let mut p = Parser { chars: &bytes, pos: 0 };
    p.espacos();
    let v = p.valor()?;
    p.espacos();
    if p.pos != bytes.len() {
        return Err(format!("lixo após o JSON na posição {}", p.pos));
    }
    Ok(v)
}

struct Parser<'a> {
    chars: &'a [char],
    pos: usize,
}

impl Parser<'_> {
    fn espacos(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }
    fn atual(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn espera(&mut self, c: char) -> Result<(), String> {
        self.espacos();
        if self.atual() == Some(c) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado '{c}' na posição {}", self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.atual() {
            Some('{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.espacos();
                if self.atual() == Some('}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    self.espacos();
                    let chave = self.texto()?;
                    self.espera(':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.espacos();
                    match self.atual() {
                        Some(',') => self.pos += 1,
                        Some('}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err(format!("esperado ',' ou '}}' na posição {}", self.pos)),
                    }
                }
            }
            Some('[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.espacos();
                if self.atual() == Some(']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.atual() {
                        Some(',') => self.pos += 1,
                        Some(']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperado ',' ou ']' na posição {}", self.pos)),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.texto()?)),
            Some('t') => self.literal("true", Valor::Bool(true)),
            Some('f') => self.literal("false", Valor::Bool(false)),
            Some('n') => self.literal("null", Valor::Nulo),
            Some(c) if c == '-' || c.is_ascii_digit() => self.numero(),
            _ => Err(format!("valor JSON inesperado na posição {}", self.pos)),
        }
    }
    fn literal(&mut self, palavra: &str, v: Valor) -> Result<Valor, String> {
        for c in palavra.chars() {
            if self.atual() != Some(c) {
                return Err(format!("literal inválido na posição {}", self.pos));
            }
            self.pos += 1;
        }
        Ok(v)
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9')
        {
            self.pos += 1;
        }
        let trecho: String = self.chars[inicio..self.pos].iter().collect();
        trecho
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
    fn texto(&mut self) -> Result<String, String> {
        if self.atual() != Some('"') {
            return Err(format!("esperado texto na posição {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        loop {
            let c = self.atual().ok_or("texto não fechado")?;
            self.pos += 1;
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = self.atual().ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            let hex: String = self.chars[self.pos..]
                                .iter()
                                .take(4)
                                .collect();
                            if hex.len() < 4 {
                                return Err("escape \\u incompleto".into());
                            }
                            self.pos += 4;
                            let code = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        outro => return Err(format!("escape inválido: \\{outro}")),
                    }
                }
                c => out.push(c),
            }
        }
    }
}

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Lê um campo string simples de um corpo JSON (para POSTs).
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    analisar_json(corpo).ok()?.campo(campo)?.texto().map(|s| s.to_string())
}
