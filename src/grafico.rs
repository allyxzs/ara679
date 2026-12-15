//! Gráfico SVG determinístico gerado pelo próprio agente (demo):
//! registros por regra, em tinta sobre página pautada de livro-razão,
//! com selo de cera "ÍNTEGRO".

use crate::nucleo;

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let registros = nucleo::parse_jsonl(nucleo::DEMO_JSONL).expect("demo válida");
    let selados = nucleo::selar(&registros);
    let verificacao = nucleo::verificar(&selados);
    let rel = nucleo::relatorio(&registros);
    let maior = rel.por_regra.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);

    // Pautas da página do livro.
    let mut pautas = String::new();
    let mut y = 120;
    while y < 430 {
        pautas.push_str(&format!(
            "<line x1=\"24\" y1=\"{y}\" x2=\"696\" y2=\"{y}\" stroke=\"#b9c4d6\" stroke-width=\"1\"/>\n"
        ));
        y += 36;
    }

    let mut barras = String::new();
    let mut y = 108;
    for (regra, total) in &rel.por_regra {
        let largura = 300 * total / maior;
        barras.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#24304d\">{}</text>\n\
             <rect x=\"270\" y=\"{y}\" width=\"{largura}\" height=\"20\" fill=\"#24304d\"/>\n\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#24304d\">{total}</text>\n",
            y + 15,
            escapar(regra),
            282 + largura,
            y + 15
        ));
        y += 36;
    }

    let selo = if verificacao.integro {
        "<circle cx=\"612\" cy=\"368\" r=\"46\" fill=\"#9e2b25\"/>\n\
         <circle cx=\"612\" cy=\"368\" r=\"36\" fill=\"none\" stroke=\"#f3d9c8\" stroke-width=\"2\"/>\n\
         <text x=\"612\" y=\"364\" font-size=\"15\" fill=\"#f8e8d8\" text-anchor=\"middle\">ÍNTEGRO</text>\n\
         <text x=\"612\" y=\"384\" font-size=\"11\" fill=\"#f8e8d8\" text-anchor=\"middle\">8 selos</text>"
    } else {
        "<text x=\"612\" y=\"368\" font-size=\"18\" fill=\"#9e2b25\" text-anchor=\"middle\">ADULTERADO</text>"
    };

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"460\" \
         viewBox=\"0 0 720 460\" font-family=\"Georgia, 'Times New Roman', serif\">\n\
         <rect width=\"720\" height=\"460\" fill=\"#4a3220\"/>\n\
         <rect x=\"16\" y=\"16\" width=\"688\" height=\"428\" fill=\"#f7efdb\"/>\n\
         <line x1=\"56\" y1=\"16\" x2=\"56\" y2=\"444\" stroke=\"#c46a5e\" stroke-width=\"2\"/>\n\
         {pautas}\
         <text x=\"40\" y=\"52\" font-size=\"24\" fill=\"#24304d\">ARA 679 — Auditor de Automações</text>\n\
         <text x=\"40\" y=\"80\" font-size=\"15\" fill=\"#6a5a44\">demo local: {} registros por regra · período {} a {} · cadeia íntegra</text>\n\
         {barras}\
         {selo}\n\
         <text x=\"40\" y=\"428\" font-size=\"13\" fill=\"#6a5a44\">hash SHA-256 encadeado · quem fez o quê, quando e por qual regra</text>\n\
         </svg>\n",
        rel.total, rel.periodo_inicio, rel.periodo_fim
    )
}
