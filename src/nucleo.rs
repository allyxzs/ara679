//! Núcleo do ARA 679 — Auditor de Automações.
//!
//! Trilha de auditoria local: cada registro (quando, quem, ação, alvo,
//! regra, resultado) recebe um selo SHA-256 do selo anterior + conteúdo.
//! Alterar qualquer campo antigo quebra a cadeia daquele registro em
//! diante, e a verificação aponta o primeiro registro quebrado.
//! Tudo offline, só stdlib; segredos são mascarados antes de selar.

use crate::json::{self, Valor};
use crate::sha256::sha256_hex;
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";

/// Selo "anterior" do primeiro registro: 64 zeros.
pub const GENESIS: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    pub quando: String, // ISO 8601 local, ordenável como texto
    pub quem: String,   // ator: automação, robô, pessoa…
    pub acao: String,   // o quê foi feito
    pub alvo: String,   // sobre o quê
    pub regra: String,  // por qual regra a automação agiu
    pub resultado: String,
    pub anterior: String, // selo do registro anterior ("" se não informado)
    pub hash: String,     // selo deste registro ("" se não informado)
}

/// Mascara segredos antes de qualquer saída (e antes de selar):
/// token=<redacted>, Bearer …, senhas, sequências longas de dígitos e e-mails.
pub fn mascarar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let palavras: Vec<&str> = texto.split(' ').collect();
    let mut i = 0;
    while i < palavras.len() {
        let p = palavras[i];
        let minuscula = p.to_lowercase();
        if minuscula == "bearer" && i + 1 < palavras.len() {
            saida.push_str(p);
            saida.push_str(" ••••");
            i += 2;
        } else if ["token=", "senha=", "password=", "apikey=", "api_key="]
            .iter()
            .any(|k| minuscula.contains(k))
        {
            let pos = p.find('=').unwrap();
            saida.push_str(&p[..=pos]);
            saida.push_str("••••");
            i += 1;
        } else if p.contains('@') && p.contains('.') {
            let (antes, depois) = p.split_once('@').unwrap();
            let inicial: String = antes.chars().take(1).collect();
            saida.push_str(&format!("{inicial}•••@{depois}"));
            i += 1;
        } else {
            let digitos = p.chars().filter(|c| c.is_ascii_digit()).count();
            let so_digitos = p.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | '.'));
            // 11+ dígitos: telefone/CPF/cartão. Datas ISO (8 dígitos) ficam.
            if so_digitos && digitos >= 11 {
                let ultimos: String = p
                    .chars()
                    .rev()
                    .take(4)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                saida.push_str(&format!("••••{ultimos}"));
            } else {
                saida.push_str(p);
            }
            i += 1;
        }
        if i < palavras.len() {
            saida.push(' ');
        }
    }
    saida
}

fn campo_texto(m: &BTreeMap<String, Valor>, chave: &str) -> String {
    match m.get(chave) {
        Some(Valor::Texto(s)) => s.clone(),
        Some(Valor::Numero(n)) => format!("{n}"),
        _ => String::new(),
    }
}

/// Lê registros em JSONL: um objeto plano por linha com quando, quem,
/// acao, alvo, regra, resultado (e, opcionalmente, anterior/hash de uma
/// trilha já selada). Linhas vazias e comentários com # são ignorados.
pub fn parse_jsonl(texto: &str) -> Result<Vec<Registro>, String> {
    let mut registros = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let mapa = json::parse_objeto(linha).map_err(|e| format!("linha {}: {e}", n + 1))?;
        let quando = campo_texto(&mapa, "quando");
        let quem = campo_texto(&mapa, "quem");
        let acao = campo_texto(&mapa, "acao");
        let regra = campo_texto(&mapa, "regra");
        if quando.is_empty() || quem.is_empty() || acao.is_empty() || regra.is_empty() {
            return Err(format!(
                "linha {}: quando, quem, acao e regra são obrigatórios",
                n + 1
            ));
        }
        registros.push(Registro {
            quando,
            quem: mascarar(&quem),
            acao: mascarar(&acao),
            alvo: mascarar(&campo_texto(&mapa, "alvo")),
            regra: mascarar(&regra),
            resultado: mascarar(&campo_texto(&mapa, "resultado")),
            anterior: campo_texto(&mapa, "anterior").to_lowercase(),
            hash: campo_texto(&mapa, "hash").to_lowercase(),
        });
    }
    Ok(registros)
}

/// Conteúdo canônico que entra no selo: anterior|quando|quem|acao|alvo|regra|resultado.
pub fn conteudo_canonico(anterior: &str, r: &Registro) -> String {
    format!(
        "{anterior}|{}|{}|{}|{}|{}|{}",
        r.quando, r.quem, r.acao, r.alvo, r.regra, r.resultado
    )
}

pub fn selo(anterior: &str, r: &Registro) -> String {
    sha256_hex(conteudo_canonico(anterior, r).as_bytes())
}

/// Sela a trilha: preenche anterior/hash de cada registro em cadeia.
pub fn selar(registros: &[Registro]) -> Vec<Registro> {
    let mut anterior = GENESIS.to_string();
    let mut selados = Vec::with_capacity(registros.len());
    for r in registros {
        let mut novo = r.clone();
        novo.anterior = anterior.clone();
        novo.hash = selo(&anterior, r);
        anterior = novo.hash.clone();
        selados.push(novo);
    }
    selados
}

#[derive(Debug, Clone, PartialEq)]
pub struct Verificacao {
    pub integro: bool,
    /// Número (começando em 1) do primeiro registro quebrado, se houver.
    pub primeiro_quebrado: Option<usize>,
    pub motivo: String,
    /// Quantos registros traziam selo informado para conferir.
    pub selos_informados: usize,
}

/// Recalcula a cadeia e confere os selos informados. O primeiro registro
/// cujo `anterior` ou `hash` não confere é o ponto da adulteração:
/// dali em diante nada mais é confiável, mesmo que volte a "fechar".
pub fn verificar(registros: &[Registro]) -> Verificacao {
    let mut anterior = GENESIS.to_string();
    let mut selos_informados = 0;
    for (i, r) in registros.iter().enumerate() {
        let numero = i + 1;
        if !r.anterior.is_empty() {
            selos_informados += 1;
            if r.anterior != anterior {
                return Verificacao {
                    integro: false,
                    primeiro_quebrado: Some(numero),
                    motivo: format!(
                        "registro {numero}: campo anterior não aponta para o selo do registro anterior"
                    ),
                    selos_informados,
                };
            }
        }
        let calculado = selo(&anterior, r);
        if !r.hash.is_empty() {
            if r.anterior.is_empty() {
                selos_informados += 1;
            }
            if r.hash != calculado {
                return Verificacao {
                    integro: false,
                    primeiro_quebrado: Some(numero),
                    motivo: format!(
                        "registro {numero}: hash não confere com o conteúdo (conteúdo alterado depois de selado)"
                    ),
                    selos_informados,
                };
            }
        }
        anterior = calculado;
    }
    Verificacao {
        integro: true,
        primeiro_quebrado: None,
        motivo: if selos_informados == 0 {
            "nenhum selo informado: trilha selada agora, sem o que conferir do passado"
                .to_string()
        } else {
            "todos os selos conferem, do primeiro ao último registro".to_string()
        },
        selos_informados,
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filtro {
    pub quem: Option<String>,
    pub acao: Option<String>,
    pub alvo: Option<String>,
    pub regra: Option<String>,
    pub resultado: Option<String>,
    pub desde: Option<String>,
    pub ate: Option<String>,
}

fn contem(campo: &str, termo: &Option<String>) -> bool {
    match termo {
        None => true,
        Some(t) => campo.to_lowercase().contains(&t.to_lowercase()),
    }
}

/// Consulta quem/quê/quando/regra com filtros combináveis (todos precisam
/// casar). Texto casa por trecho, sem diferenciar maiúsculas; desde/ate
/// comparam o ISO como texto (aceita só a data, ex.: 2026-12-15).
/// Devolve (número do registro na trilha, registro).
pub fn consultar<'a>(registros: &'a [Registro], filtro: &Filtro) -> Vec<(usize, &'a Registro)> {
    registros
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            contem(&r.quem, &filtro.quem)
                && contem(&r.acao, &filtro.acao)
                && contem(&r.alvo, &filtro.alvo)
                && contem(&r.regra, &filtro.regra)
                && contem(&r.resultado, &filtro.resultado)
                && filtro
                    .desde
                    .as_ref()
                    .map(|d| r.quando.as_str() >= d.as_str() || r.quando.starts_with(d.as_str()))
                    .unwrap_or(true)
                && filtro
                    .ate
                    .as_ref()
                    .map(|a| r.quando.as_str() <= a.as_str() || r.quando.starts_with(a.as_str()))
                    .unwrap_or(true)
        })
        .map(|(i, r)| (i + 1, r))
        .collect()
}

fn contar<'a>(valores: impl Iterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut mapa: BTreeMap<&str, usize> = BTreeMap::new();
    for v in valores {
        *mapa.entry(v).or_default() += 1;
    }
    let mut lista: Vec<(String, usize)> =
        mapa.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
    lista.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    lista
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub total: usize,
    pub periodo_inicio: String,
    pub periodo_fim: String,
    pub por_ator: Vec<(String, usize)>,
    pub por_acao: Vec<(String, usize)>,
    pub por_regra: Vec<(String, usize)>,
    pub por_resultado: Vec<(String, usize)>,
}

pub fn relatorio(registros: &[Registro]) -> Relatorio {
    Relatorio {
        total: registros.len(),
        periodo_inicio: registros
            .iter()
            .map(|r| r.quando.clone())
            .min()
            .unwrap_or_default(),
        periodo_fim: registros
            .iter()
            .map(|r| r.quando.clone())
            .max()
            .unwrap_or_default(),
        por_ator: contar(registros.iter().map(|r| r.quem.as_str())),
        por_acao: contar(registros.iter().map(|r| r.acao.as_str())),
        por_regra: contar(registros.iter().map(|r| r.regra.as_str())),
        por_resultado: contar(registros.iter().map(|r| r.resultado.as_str())),
    }
}

fn contagens_json(chave: &str, lista: &[(String, usize)]) -> String {
    let itens: Vec<String> = lista
        .iter()
        .map(|(nome, n)| format!("{{{}:{},\"total\":{n}}}", json::texto(chave), json::texto(nome)))
        .collect();
    format!("[{}]", itens.join(","))
}

pub fn relatorio_json(rel: &Relatorio, verificacao: &Verificacao) -> String {
    format!(
        "{{\"total\":{},\"periodo\":{{\"inicio\":{},\"fim\":{}}},\"por_ator\":{},\"por_acao\":{},\"por_regra\":{},\"por_resultado\":{},\"integridade\":{}}}",
        rel.total,
        json::texto(&rel.periodo_inicio),
        json::texto(&rel.periodo_fim),
        contagens_json("ator", &rel.por_ator),
        contagens_json("acao", &rel.por_acao),
        contagens_json("regra", &rel.por_regra),
        contagens_json("resultado", &rel.por_resultado),
        json::texto(if verificacao.integro {
            "íntegra"
        } else {
            "adulterada"
        })
    )
}

fn registro_json(numero: usize, informado: &Registro, selado: &Registro, quebrado: bool) -> String {
    let hash_exibido = if informado.hash.is_empty() {
        &selado.hash
    } else {
        &informado.hash
    };
    let anterior_exibido = if informado.anterior.is_empty() {
        &selado.anterior
    } else {
        &informado.anterior
    };
    format!(
        "{{\"numero\":{numero},\"quando\":{},\"quem\":{},\"acao\":{},\"alvo\":{},\"regra\":{},\"resultado\":{},\"anterior\":{},\"hash\":{},\"hash_calculado\":{},\"quebrado\":{quebrado}}}",
        json::texto(&selado.quando),
        json::texto(&selado.quem),
        json::texto(&selado.acao),
        json::texto(&selado.alvo),
        json::texto(&selado.regra),
        json::texto(&selado.resultado),
        json::texto(anterior_exibido),
        json::texto(hash_exibido),
        json::texto(&selado.hash)
    )
}

/// Auditoria completa em JSON: cadeia selada + verificação + relatório.
pub fn auditar(texto_jsonl: &str) -> Result<String, String> {
    let registros = parse_jsonl(texto_jsonl)?;
    Ok(auditar_registros(&registros))
}

pub fn auditar_registros(registros: &[Registro]) -> String {
    let verificacao = verificar(registros);
    let selados = selar(registros);
    let rel = relatorio(registros);
    let linhas: Vec<String> = registros
        .iter()
        .zip(selados.iter())
        .enumerate()
        .map(|(i, (informado, selado))| {
            registro_json(
                i + 1,
                informado,
                selado,
                verificacao.primeiro_quebrado == Some(i + 1),
            )
        })
        .collect();
    let quebrado = match verificacao.primeiro_quebrado {
        Some(n) => n.to_string(),
        None => "null".to_string(),
    };
    let hash_final = selados.last().map(|r| r.hash.clone()).unwrap_or_default();
    format!(
        "{{\"simulacao_local\":true,\"total\":{},\"integro\":{},\"primeiro_quebrado\":{quebrado},\"motivo\":{},\"selos_informados\":{},\"hash_final\":{},\"registros\":[{}],\"relatorio\":{}}}",
        registros.len(),
        verificacao.integro,
        json::texto(&verificacao.motivo),
        verificacao.selos_informados,
        json::texto(&hash_final),
        linhas.join(","),
        relatorio_json(&rel, &verificacao)
    )
}

/// Serializa registros selados em JSONL (formato de exemplo/trilha.jsonl).
pub fn selar_jsonl(texto_jsonl: &str) -> Result<String, String> {
    let selados = selar(&parse_jsonl(texto_jsonl)?);
    let mut out = String::new();
    for r in &selados {
        out.push_str(&format!(
            "{{\"quando\":{},\"quem\":{},\"acao\":{},\"alvo\":{},\"regra\":{},\"resultado\":{},\"anterior\":{},\"hash\":{}}}\n",
            json::texto(&r.quando),
            json::texto(&r.quem),
            json::texto(&r.acao),
            json::texto(&r.alvo),
            json::texto(&r.regra),
            json::texto(&r.resultado),
            json::texto(&r.anterior),
            json::texto(&r.hash)
        ));
    }
    Ok(out)
}

/// Trilha fictícia fixa da demo (15/12/2026, manhã de automações da casa).
pub const DEMO_JSONL: &str = r#"{"quando":"2026-12-15T08:00","quem":"robo-backup","acao":"copiar","alvo":"pasta documentos","regra":"backup-diario","resultado":"ok"}
{"quando":"2026-12-15T08:05","quem":"robo-backup","acao":"verificar","alvo":"copia 2026-12-15","regra":"backup-diario","resultado":"ok"}
{"quando":"2026-12-15T09:12","quem":"organizador","acao":"mover","alvo":"fatura-dezembro.pdf","regra":"organizar-downloads","resultado":"ok"}
{"quando":"2026-12-15T09:13","quem":"organizador","acao":"renomear","alvo":"IMG_2041.jpg","regra":"organizar-fotos","resultado":"ok"}
{"quando":"2026-12-15T10:30","quem":"vigia","acao":"bloquear","alvo":"tentativa de login token=<redacted>","regra":"protecao-login","resultado":"bloqueado"}
{"quando":"2026-12-15T11:00","quem":"robo-backup","acao":"apagar","alvo":"copia antiga 2026-11-15","regra":"retencao-30-dias","resultado":"ok"}
{"quando":"2026-12-15T11:20","quem":"publicador","acao":"publicar","alvo":"relatorio semanal","regra":"publicar-sexta","resultado":"ok"}
{"quando":"2026-12-15T12:00","quem":"organizador","acao":"mover","alvo":"contrato.pdf","regra":"organizar-downloads","resultado":"aguardando-aprovacao"}
"#;

/// Demo determinística: sela a trilha fictícia, confere a íntegra e mostra
/// uma cópia adulterada (resultado do registro 5 trocado de "bloqueado"
/// para "permitido", mantendo os selos) sendo detectada no registro 5.
pub fn demo() -> String {
    let registros = parse_jsonl(DEMO_JSONL).expect("demo embutida é válida");
    let selados = selar(&registros);
    let base = auditar_registros(&selados);

    let mut adulterados = selados.clone();
    adulterados[4].resultado = "permitido".to_string();
    let verificacao = verificar(&adulterados);
    let quebrado = verificacao
        .primeiro_quebrado
        .map(|n| n.to_string())
        .unwrap_or_else(|| "null".to_string());

    // Insere o bloco da adulteração antes da chave final do JSON da base.
    let extra = format!(
        ",\"adulteracao_demo\":{{\"descricao\":{},\"integro\":{},\"primeiro_quebrado\":{quebrado},\"motivo\":{}}}}}",
        json::texto(
            "cópia da trilha com o resultado do registro 5 trocado de bloqueado para permitido, selos mantidos"
        ),
        verificacao.integro,
        json::texto(&verificacao.motivo)
    );
    format!("{}{}", &base[..base.len() - 1], extra)
}
