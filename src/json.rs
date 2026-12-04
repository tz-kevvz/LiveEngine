//! Lector de JSON minimo, para no depender de librerias externas.
#[derive(Debug)]
pub enum Json { Otro, Num(f64), Texto(String), Lista(Vec<Json>), Objeto(Vec<(String, Json)>) }

impl Json {
    pub fn get(&self, clave: &str) -> Option<&Json> {
        match self { Json::Objeto(o) => o.iter().find(|(k, _)| k == clave).map(|(_, v)| v), _ => None }
    }
    pub fn texto(&self) -> Option<&str> { match self { Json::Texto(s) => Some(s), _ => None } }
    pub fn num(&self) -> Option<f64> { match self { Json::Num(n) => Some(*n), _ => None } }
    pub fn lista(&self) -> &[Json] { match self { Json::Lista(l) => l, _ => &[] } }
}

pub fn leer(s: &str) -> Option<Json> {
    let mut p = Lector { c: s.chars().collect(), i: 0 };
    p.valor(0)
}

struct Lector { c: Vec<char>, i: usize }

impl Lector {
    fn ver(&mut self) -> Option<char> {
        while self.c.get(self.i).is_some_and(|c| c.is_whitespace()) { self.i += 1; }
        self.c.get(self.i).copied()
    }
    fn sig(&mut self) -> Option<char> { let c = self.c.get(self.i).copied(); self.i += 1; c }

    fn valor(&mut self, nivel: u32) -> Option<Json> {
        if nivel > 32 { return None; }
        match self.ver()? {
            '"' => Some(Json::Texto(self.cadena()?)),
            abre @ ('{' | '[') => {
                self.i += 1;
                let cierra = if abre == '{' { '}' } else { ']' };
                let (mut obj, mut lista) = (Vec::new(), Vec::new());
                loop {
                    match self.ver()? {
                        c if c == cierra => { self.i += 1; break; }
                        ',' => self.i += 1,
                        _ if abre == '{' => {
                            let k = self.cadena()?;
                            if self.ver()? != ':' { return None; }
                            self.i += 1;
                            obj.push((k, self.valor(nivel + 1)?));
                        }
                        _ => lista.push(self.valor(nivel + 1)?),
                    }
                }
                Some(if abre == '{' { Json::Objeto(obj) } else { Json::Lista(lista) })
            }
            _ => {
                let ini = self.i;
                while self.c.get(self.i).is_some_and(|c| !",]} \t\r\n".contains(*c)) { self.i += 1; }
                let t: String = self.c[ini..self.i].iter().collect();
                match t.as_str() {
                    "true" | "false" | "null" => Some(Json::Otro),
                    _ => t.parse().ok().map(Json::Num),
                }
            }
        }
    }

    fn hex4(&mut self) -> Option<u16> {
        let t: String = self.c.get(self.i..self.i + 4)?.iter().collect();
        self.i += 4;
        u16::from_str_radix(&t, 16).ok()
    }

    fn cadena(&mut self) -> Option<String> {
        if self.ver()? != '"' { return None; }
        self.i += 1;
        let mut u: Vec<u16> = Vec::new();
        loop {
            let c = match self.sig()? {
                '"' => return Some(String::from_utf16_lossy(&u)),
                '\\' => match self.sig()? {
                    'n' => '\n', 't' => '\t', 'r' => '\r', 'b' => '\u{8}', 'f' => '\u{c}',
                    'u' => { u.push(self.hex4()?); continue; }
                    c => c,
                },
                c => c,
            };
            u.extend_from_slice(c.encode_utf16(&mut [0; 2]));
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn lee_respuesta_tipo_pixabay() {
        let j = leer(r#"{"total":2,"hits":[{"id":7,"user":"José 🌊","tags":"mar, \"ola\"",
            "ok":true,"videos":{"medium":{"url":"https:\/\/x\/a.mp4","width":1920}}}]}"#).unwrap();
        let h = &j.get("hits").unwrap().lista()[0];
        assert_eq!(h.get("id").unwrap().num(), Some(7.0));
        assert_eq!(h.get("user").unwrap().texto(), Some("José 🌊"));
        assert_eq!(h.get("tags").unwrap().texto(), Some("mar, \"ola\""));
        let url = h.get("videos").unwrap().get("medium").unwrap().get("url").unwrap();
        assert_eq!(url.texto(), Some("https://x/a.mp4"));
    }
    #[test]
    fn rechaza_basura() {
        for s in ["", "{", "[1,", "\"abc", "{1:2}", "<html>"] { assert!(leer(s).is_none(), "{s}"); }
    }
}
