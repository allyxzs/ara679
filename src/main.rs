//! ARA 679 — Auditor de Automações (CLI + servidor local 127.0.0.1:6790).

use ara679::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 679 Auditor de Automações — quem fez o quê, quando e por qual regra.

Uso: ara679 <comando> [opções]

Comandos:
  demo                          demonstração offline: trilha íntegra selada
                                + cópia adulterada detectada no registro 5
  verificar ARQUIVO.jsonl       confere os selos da trilha; aponta o primeiro
                                registro quebrado (sai com código 1 se adulterada)
  consultar [filtros] ARQUIVO   consulta quem/quê/quando/regra (combináveis):
                                  --quem X --acao X --alvo X --regra X
                                  --resultado X --desde DATA --ate DATA
  relatorio ARQUIVO.jsonl       contagens por ator/ação/regra, período e
                                integridade (JSON)
  selar ARQUIVO.jsonl           imprime a trilha em JSONL com anterior/hash
                                preenchidos (para guardar e verificar depois)
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             livro de auditoria web em 127.0.0.1:6790
  --version / --help

Cada registro: {\"quando\",\"quem\",\"acao\",\"alvo\",\"regra\",\"resultado\"}
e, numa trilha já selada, também \"anterior\" e \"hash\" (SHA-256 encadeado).
Demo, testes e CI são 100% offline. Segredos sempre mascarados (••••).
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn consultar(args: &[String]) -> Result<(), String> {
    let filtro = nucleo::Filtro {
        quem: opcao(args, "--quem"),
        acao: opcao(args, "--acao"),
        alvo: opcao(args, "--alvo"),
        regra: opcao(args, "--regra"),
        resultado: opcao(args, "--resultado"),
        desde: opcao(args, "--desde"),
        ate: opcao(args, "--ate"),
    };
    // O arquivo é o último argumento que não é opção nem valor de opção.
    let mut caminho: Option<&String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i].starts_with("--") {
            i += 2;
        } else {
            caminho = Some(&args[i]);
            i += 1;
        }
    }
    let caminho = caminho.ok_or("informe o arquivo .jsonl")?;
    let registros = nucleo::parse_jsonl(&ler_arquivo(caminho)?)?;
    let selados = nucleo::selar(&registros);
    let achados = nucleo::consultar(&selados, &filtro);
    for (numero, r) in &achados {
        println!(
            "{numero}. {} {} {} {} [regra {}] -> {} #{}",
            r.quando,
            r.quem,
            r.acao,
            r.alvo,
            r.regra,
            r.resultado,
            &r.hash[..10]
        );
    }
    println!("{} registro(s) na consulta", achados.len());
    Ok(())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    // Lê cabeçalho + corpo inteiro (Content-Length), sem rede externa.
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut corpo_esperado: Option<usize> = None;
    loop {
        let lidos = fluxo.read(&mut buf).unwrap_or(0);
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        let texto = String::from_utf8_lossy(&dados);
        if let Some(pos) = texto.find("\r\n\r\n") {
            if corpo_esperado.is_none() {
                corpo_esperado = texto[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse::<usize>().ok())
                    })
                    .or(Some(0));
            }
            if dados.len() >= pos + 4 + corpo_esperado.unwrap_or(0) {
                break;
            }
        }
        if dados.len() > 1_048_576 {
            break;
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara679\",\"porta\":6790}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/auditar") => match nucleo::auditar(&corpo) {
            Ok(json) => responder(&mut fluxo, "200 OK", "application/json; charset=utf-8", &json),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 679 Auditor de Automações em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<u8, String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(0)
        }
        "--version" | "version" => {
            println!("ara679 {}", nucleo::VERSAO);
            Ok(0)
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(0)
        }
        "verificar" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            let registros = nucleo::parse_jsonl(&ler_arquivo(caminho)?)?;
            let verificacao = nucleo::verificar(&registros);
            if verificacao.integro {
                let selados = nucleo::selar(&registros);
                let hash_final = selados.last().map(|r| r.hash.as_str()).unwrap_or("-");
                println!(
                    "trilha íntegra: {} registro(s), {} selo(s) conferido(s); hash final {hash_final}",
                    registros.len(),
                    verificacao.selos_informados
                );
                Ok(0)
            } else {
                println!(
                    "ADULTERAÇÃO detectada: primeiro registro quebrado é o nº {} — {}",
                    verificacao.primeiro_quebrado.unwrap_or(0),
                    verificacao.motivo
                );
                Ok(1)
            }
        }
        "consultar" => {
            consultar(resto)?;
            Ok(0)
        }
        "relatorio" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            let registros = nucleo::parse_jsonl(&ler_arquivo(caminho)?)?;
            let verificacao = nucleo::verificar(&registros);
            println!(
                "{}",
                nucleo::relatorio_json(&nucleo::relatorio(&registros), &verificacao)
            );
            Ok(0)
        }
        "selar" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            print!("{}", nucleo::selar_jsonl(&ler_arquivo(caminho)?)?);
            Ok(0)
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(0)
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(6790);
            servir(porta)?;
            Ok(0)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(codigo) => ExitCode::from(codigo),
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
