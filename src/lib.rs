//! Validadores e geradores brasileiros: CPF, CNPJ (inclusive o novo
//! CNPJ alfanumérico) e PIS/PASEP, sem dependências.
//!
//! Os números gerados são fictícios e servem apenas para testes
//! e desenvolvimento.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Gerador pseudoaleatório simples (LCG), sem dependências.
/// Não é criptograficamente seguro: serve só para dados de teste.
struct Rng {
    state: u64,
}

impl Rng {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e3779b97f4a7c15);
        let n = COUNTER.fetch_add(0x9e3779b97f4a7c15, Ordering::Relaxed);
        let mut state = nanos ^ n ^ 0xa0761d6478bd642f;
        if state == 0 {
            state = 0x9e3779b97f4a7c15;
        }
        Rng { state }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state >> 33
    }

    fn below(&mut self, n: u32) -> u32 {
        (self.next_u64() % n as u64) as u32
    }
}

fn digits(s: &str) -> Vec<u32> {
    s.chars()
        .filter(|c| c.is_ascii_digit())
        .map(|c| c as u32 - '0' as u32)
        .collect()
}

fn dv_mod11(sum: u32) -> u32 {
    let r = sum % 11;
    if r < 2 {
        0
    } else {
        11 - r
    }
}

// ---------- CPF ----------

fn cpf_dvs(base: &[u32]) -> (u32, u32) {
    let mut sum1 = 0;
    for i in 0..9 {
        sum1 += base[i] * (10 - i as u32);
    }
    let d1 = dv_mod11(sum1);
    let mut sum2 = d1 * 2;
    for i in 0..9 {
        sum2 += base[i] * (11 - i as u32);
    }
    (d1, dv_mod11(sum2))
}

/// Valida um CPF, com ou sem máscara (`529.982.247-25` ou `52998224725`).
pub fn validar_cpf(s: &str) -> bool {
    let d = digits(s);
    if d.len() != 11 || d.iter().all(|&x| x == d[0]) {
        return false;
    }
    let (d1, d2) = cpf_dvs(&d[..9]);
    d[9] == d1 && d[10] == d2
}

/// Gera um CPF fictício válido, com máscara, apenas para testes.
pub fn gerar_cpf() -> String {
    let mut rng = Rng::new();
    let mut base: Vec<u32> = (0..9).map(|_| rng.below(10)).collect();
    if base.iter().all(|&x| x == base[0]) {
        base[0] = (base[0] + 1) % 10;
    }
    let (d1, d2) = cpf_dvs(&base);
    format!(
        "{}{}{}.{}{}{}.{}{}{}-{}{}",
        base[0], base[1], base[2], base[3], base[4], base[5], base[6], base[7], base[8], d1, d2
    )
}

// ---------- CNPJ ----------

fn cnpj_dvs(vals: &[u32]) -> (u32, u32) {
    let w1: [u32; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let w2: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let mut sum1 = 0;
    for i in 0..12 {
        sum1 += vals[i] * w1[i];
    }
    let d1 = dv_mod11(sum1);
    let mut sum2 = d1 * w2[12];
    for i in 0..12 {
        sum2 += vals[i] * w2[i];
    }
    (d1, dv_mod11(sum2))
}

/// Valida um CNPJ numérico ou alfanumérico, com ou sem máscara.
///
/// No formato alfanumérico são 14 caracteres: os 12 primeiros podem
/// ser letras ou dígitos (valor = código ASCII - 48) e os 2 últimos
/// são os dígitos verificadores numéricos, calculados por módulo 11.
pub fn validar_cnpj(s: &str) -> bool {
    let chars: Vec<char> = s
        .chars()
        .filter(|c| !matches!(c, '.' | '/' | '-' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if chars.len() != 14 || chars.iter().all(|&c| c == chars[0]) {
        return false;
    }
    if !chars[..12].iter().all(|c| c.is_ascii_alphanumeric()) {
        return false;
    }
    if !chars[12..].iter().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let vals: Vec<u32> = chars[..12].iter().map(|&c| c as u32 - 48).collect();
    let (d1, d2) = cnpj_dvs(&vals);
    chars[12] as u32 - '0' as u32 == d1 && chars[13] as u32 - '0' as u32 == d2
}

fn format_cnpj(t: &str) -> String {
    format!(
        "{}.{}.{}/{}-{}",
        &t[0..2],
        &t[2..5],
        &t[5..8],
        &t[8..12],
        &t[12..14]
    )
}

/// Gera um CNPJ numérico fictício válido (filial 0001), apenas para testes.
pub fn gerar_cnpj() -> String {
    let mut rng = Rng::new();
    let mut base: Vec<u32> = (0..8).map(|_| rng.below(10)).collect();
    base.extend_from_slice(&[0, 0, 0, 1]);
    let (d1, d2) = cnpj_dvs(&base);
    let mut t = String::new();
    for d in &base {
        t.push_str(&d.to_string());
    }
    t.push_str(&d1.to_string());
    t.push_str(&d2.to_string());
    format_cnpj(&t)
}

/// Gera um CNPJ alfanumérico fictício válido, apenas para testes.
pub fn gerar_cnpj_alfanumerico() -> String {
    const CHARS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut rng = Rng::new();
    let mut chars: Vec<char> = (0..12)
        .map(|_| CHARS[rng.below(CHARS.len() as u32) as usize] as char)
        .collect();
    if chars.iter().all(|&c| c == chars[0]) {
        chars[0] = if chars[0] == '0' { '1' } else { '0' };
    }
    let vals: Vec<u32> = chars.iter().map(|&c| c as u32 - 48).collect();
    let (d1, d2) = cnpj_dvs(&vals);
    let mut t: String = chars.iter().collect();
    t.push_str(&d1.to_string());
    t.push_str(&d2.to_string());
    format_cnpj(&t)
}

// ---------- PIS/PASEP ----------

fn pis_dv(base: &[u32]) -> u32 {
    let w: [u32; 10] = [3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let mut sum = 0;
    for i in 0..10 {
        sum += base[i] * w[i];
    }
    let dv = 11 - (sum % 11);
    if dv >= 10 {
        0
    } else {
        dv
    }
}

/// Valida um PIS/PASEP de 11 dígitos, com ou sem máscara.
pub fn validar_pis(s: &str) -> bool {
    let d = digits(s);
    if d.len() != 11 || d.iter().all(|&x| x == d[0]) {
        return false;
    }
    d[10] == pis_dv(&d[..10])
}

/// Gera um PIS/PASEP fictício válido, com máscara, apenas para testes.
pub fn gerar_pis() -> String {
    let mut rng = Rng::new();
    let mut base: Vec<u32> = (0..10).map(|_| rng.below(10)).collect();
    if base.iter().all(|&x| x == base[0]) {
        base[0] = (base[0] + 1) % 10;
    }
    let dv = pis_dv(&base);
    format!(
        "{}{}{}.{}{}{}{}{}.{}{}-{}",
        base[0], base[1], base[2], base[3], base[4], base[5], base[6], base[7], base[8],
        base[9], dv
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf_exemplos() {
        assert!(validar_cpf("529.982.247-25"));
        assert!(validar_cpf("52998224725"));
        assert!(!validar_cpf("529.982.247-26"));
        assert!(!validar_cpf("111.111.111-11"));
        assert!(!validar_cpf("123"));
    }

    #[test]
    fn cnpj_exemplos() {
        assert!(validar_cnpj("11.222.333/0001-81"));
        assert!(validar_cnpj("12.ABC.345/01DE-35"));
        assert!(validar_cnpj("12abc34501de35"));
        assert!(!validar_cnpj("11.222.333/0001-82"));
        assert!(!validar_cnpj("12.ABC.345/01DE-36"));
    }

    #[test]
    fn pis_exemplos() {
        assert!(validar_pis("120.12345.67-2"));
        assert!(validar_pis("12012345672"));
        assert!(!validar_pis("120.12345.67-3"));
        assert!(!validar_pis("11111111111"));
    }

    #[test]
    fn gerados_sao_validos() {
        for _ in 0..100 {
            assert!(validar_cpf(&gerar_cpf()));
            assert!(validar_cnpj(&gerar_cnpj()));
            assert!(validar_cnpj(&gerar_cnpj_alfanumerico()));
            assert!(validar_pis(&gerar_pis()));
        }
    }
}
