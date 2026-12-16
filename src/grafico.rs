//! `assets/grafico.svg`: quadro da portaria com barras empilhadas por
//! rota (passaram / negadas / barradas no limite), gerado pelo próprio
//! código a partir da demo — determinístico byte a byte.

use crate::exemplo::resultado_demo;
use crate::nucleo::Resultado;

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    grafico_de(&resultado_demo())
}

pub fn grafico_de(r: &Resultado) -> String {
    let largura = 920;
    let margem_x = 250;
    let area = 560;
    let altura_linha = 56;
    let topo = 96;
    let altura = topo + r.metricas.len() as i64 * altura_linha + 84;
    let maior = r.metricas.iter().map(|m| m.total).max().unwrap_or(1).max(1) as f64;
    let escala = area as f64 / maior;

    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">\n"
    ));
    s.push_str(&format!(
        "<rect width=\"{largura}\" height=\"{altura}\" fill=\"#f3ead8\"/>\n"
    ));
    s.push_str(
        "<text x=\"36\" y=\"44\" font-family=\"Georgia,serif\" font-size=\"26\" fill=\"#3b2a1a\">ARA 759 · Gateway de APIs — movimento na portaria</text>\n",
    );
    s.push_str(
        "<text x=\"36\" y=\"70\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#6b543a\">Requisições da demo por rota: passaram, negadas (401/403) e barradas no limite (429)</text>\n",
    );

    for (i, m) in r.metricas.iter().enumerate() {
        let y = topo + i as i64 * altura_linha;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#3b2a1a\">{} {}</text>\n",
            y + 22,
            escapar_xml(&m.metodo),
            escapar_xml(&m.caminho)
        ));
        let mut x = margem_x as f64;
        for (valor, cor) in [
            (m.ok, "#2e7d4f"),
            (m.negadas, "#c98a1b"),
            (m.limitadas, "#b23a2e"),
        ] {
            if valor == 0 {
                continue;
            }
            let w = valor as f64 * escala;
            s.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{y}\" width=\"{w:.1}\" height=\"30\" fill=\"{cor}\"/>\n"
            ));
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"14\" fill=\"#ffffff\" text-anchor=\"middle\">{valor}</text>\n",
                x + w / 2.0,
                y + 20
            ));
            x += w;
        }
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"14\" fill=\"#3b2a1a\">total {}</text>\n",
            x + 12.0,
            y + 20,
            m.total
        ));
    }

    let y_legenda = topo + r.metricas.len() as i64 * altura_linha + 18;
    for (i, (rotulo, cor)) in [
        ("passaram (200)", "#2e7d4f"),
        ("negadas (401/403)", "#c98a1b"),
        ("barradas no limite (429)", "#b23a2e"),
    ]
    .iter()
    .enumerate()
    {
        let x = 36 + i as i64 * 280;
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y_legenda}\" width=\"18\" height=\"18\" fill=\"{cor}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#3b2a1a\">{rotulo}</text>\n",
            x + 26,
            y_legenda + 15
        ));
    }
    s.push_str("</svg>\n");
    s
}
