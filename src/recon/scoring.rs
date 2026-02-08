use strsim::jaro_winkler;

/// Calcula similaridade entre duas strings (0.0 - 1.0).
pub fn text_similarity(a: &str, b: &str) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    jaro_winkler(&a.to_lowercase(), &b.to_lowercase())
}

/// Score do fuzzy match convertido para escala 0-100.
/// Retorna score entre 60-80 baseado na similaridade.
pub fn fuzzy_score(similarity: f64) -> i32 {
    if similarity >= 0.95 {
        80
    } else if similarity >= 0.85 {
        70
    } else if similarity >= 0.75 {
        65
    } else if similarity >= 0.65 {
        60
    } else {
        0 // abaixo do limiar, nao considera match
    }
}

/// Verifica se valores decimais sao iguais (com tolerancia de centavo).
pub fn values_match(a_dr: f64, a_cr: f64, b_dr: f64, b_cr: f64) -> bool {
    let tolerance = 0.01;
    (a_dr - b_dr).abs() < tolerance && (a_cr - b_cr).abs() < tolerance
}

/// Verifica se contas contabeis sao iguais.
pub fn accounts_match(a: &str, b: &str) -> bool {
    a.trim() == b.trim()
}
