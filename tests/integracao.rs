use ara679::{grafico, json, nucleo, sha256};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn sha256_vetores_conhecidos() {
    // Vetores públicos do FIPS 180-4 / NIST.
    assert_eq!(
        sha256::sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256::sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256::sha256_hex(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

fn demo_selada() -> Vec<nucleo::Registro> {
    nucleo::selar(&nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap())
}

#[test]
fn encadeamento_liga_cada_registro_ao_anterior() {
    let selados = demo_selada();
    assert_eq!(selados.len(), 8);
    assert_eq!(selados[0].anterior, nucleo::GENESIS);
    for par in selados.windows(2) {
        assert_eq!(par[1].anterior, par[0].hash);
    }
    for r in &selados {
        assert_eq!(r.hash.len(), 64);
        assert_eq!(r.hash, nucleo::selo(&r.anterior, r));
    }
    let v = nucleo::verificar(&selados);
    assert!(v.integro, "{}", v.motivo);
    assert_eq!(v.primeiro_quebrado, None);
    assert_eq!(v.selos_informados, 8);
}

#[test]
fn adulteracao_detectada_no_registro_certo() {
    let mut adulterados = demo_selada();
    adulterados[4].resultado = "permitido".to_string(); // era "bloqueado"
    let v = nucleo::verificar(&adulterados);
    assert!(!v.integro);
    assert_eq!(v.primeiro_quebrado, Some(5));
    assert!(v.motivo.contains("registro 5"), "{}", v.motivo);
}

#[test]
fn adulteracao_no_primeiro_e_no_anterior() {
    let mut primeiro = demo_selada();
    primeiro[0].quem = "invasor".to_string();
    assert_eq!(nucleo::verificar(&primeiro).primeiro_quebrado, Some(1));

    let mut elo = demo_selada();
    elo[2].anterior = nucleo::GENESIS.to_string();
    let v = nucleo::verificar(&elo);
    assert!(!v.integro);
    assert_eq!(v.primeiro_quebrado, Some(3));
    assert!(v.motivo.contains("anterior"), "{}", v.motivo);
}

#[test]
fn remover_registro_do_meio_quebra_a_cadeia() {
    let mut sem_um = demo_selada();
    sem_um.remove(2); // some o registro 3; o antigo 4 vira o nº 3
    let v = nucleo::verificar(&sem_um);
    assert!(!v.integro);
    assert_eq!(v.primeiro_quebrado, Some(3));
}

#[test]
fn consultas_filtros_combinaveis() {
    let selados = demo_selada();
    let so = |f: nucleo::Filtro| {
        nucleo::consultar(&selados, &f)
            .iter()
            .map(|(n, _)| *n)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        so(nucleo::Filtro { quem: Some("robo-backup".into()), ..Default::default() }),
        vec![1, 2, 6]
    );
    assert_eq!(
        so(nucleo::Filtro { regra: Some("organizar-downloads".into()), ..Default::default() }),
        vec![3, 8]
    );
    // quem + o quê combinados
    assert_eq!(
        so(nucleo::Filtro {
            quem: Some("ORGANIZADOR".into()),
            acao: Some("mover".into()),
            ..Default::default()
        }),
        vec![3, 8]
    );
    // quando: janela de horário e só a data
    assert_eq!(
        so(nucleo::Filtro {
            desde: Some("2026-12-15T10:00".into()),
            ate: Some("2026-12-15T11:30".into()),
            ..Default::default()
        }),
        vec![5, 6, 7]
    );
    assert_eq!(
        so(nucleo::Filtro { ate: Some("2026-12-15".into()), ..Default::default() }).len(),
        8
    );
    assert!(so(nucleo::Filtro { quem: Some("ninguem".into()), ..Default::default() }).is_empty());
}

#[test]
fn relatorio_contagens_e_periodo() {
    let registros = nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap();
    let rel = nucleo::relatorio(&registros);
    assert_eq!(rel.total, 8);
    assert_eq!(rel.periodo_inicio, "2026-12-15T08:00");
    assert_eq!(rel.periodo_fim, "2026-12-15T12:00");
    assert_eq!(rel.por_ator[0], ("organizador".to_string(), 3));
    assert_eq!(rel.por_ator[1], ("robo-backup".to_string(), 3));
    assert!(rel.por_regra.contains(&("backup-diario".to_string(), 2)));
    assert!(rel.por_regra.contains(&("organizar-downloads".to_string(), 2)));
    assert!(rel.por_acao.contains(&("mover".to_string(), 2)));
    assert!(rel.por_resultado.contains(&("ok".to_string(), 6)));
    let json = nucleo::relatorio_json(&rel, &nucleo::verificar(&demo_selada()));
    assert!(json.contains("\"integridade\":\"íntegra\""), "{json}");
}

#[test]
fn segredos_mascarados_na_demo_e_antes_de_selar() {
    let d = nucleo::demo();
    assert!(!d.contains("segredo123"), "token vazou: {d}");
    assert!(d.contains("token=••••"), "{d}");
    assert_eq!(nucleo::mascarar("Authorization Bearer abc123"), "Authorization Bearer ••••");
    assert_eq!(nucleo::mascarar("senha=minhasenha ok"), "senha=•••• ok");
    assert_eq!(nucleo::mascarar("ana@empresa.com"), "a•••@empresa.com");
}

#[test]
fn demo_valores_conferidos_e_deterministica() {
    let d = nucleo::demo();
    assert_eq!(d, nucleo::demo());
    assert!(d.contains("\"total\":8"), "{d}");
    assert!(d.contains("\"integro\":true"), "{d}");
    assert!(d.contains("\"primeiro_quebrado\":null"), "{d}");
    // A cópia adulterada da demo é detectada no registro 5.
    assert!(d.contains("\"adulteracao_demo\""), "{d}");
    assert!(d.contains("\"primeiro_quebrado\":5"), "{d}");
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
}

#[test]
fn auditar_sem_selos_sela_e_com_selos_confere() {
    let sem = nucleo::auditar(nucleo::DEMO_JSONL).unwrap();
    assert!(sem.contains("\"integro\":true"), "{sem}");
    assert!(sem.contains("\"selos_informados\":0"), "{sem}");

    let selada = nucleo::selar_jsonl(nucleo::DEMO_JSONL).unwrap();
    let com = nucleo::auditar(&selada).unwrap();
    assert!(com.contains("\"integro\":true"), "{com}");
    assert!(com.contains("\"selos_informados\":8"), "{com}");

    let adulterada = selada.replace("\"resultado\":\"bloqueado\"", "\"resultado\":\"permitido\"");
    let v = nucleo::auditar(&adulterada).unwrap();
    assert!(v.contains("\"integro\":false"), "{v}");
    assert!(v.contains("\"primeiro_quebrado\":5"), "{v}");
    assert!(v.contains("\"quebrado\":true"), "{v}");
}

#[test]
fn campo_obrigatorio_e_json_invalido() {
    let erro = nucleo::parse_jsonl("{\"quando\":\"2026-12-15T08:00\",\"quem\":\"x\"}").unwrap_err();
    assert!(erro.contains("obrigatórios"), "{erro}");
    assert!(nucleo::parse_jsonl("não é json").is_err());
    let m = json::parse_objeto("{\"a\":\"oi \\\"mundo\\\"\",\"n\":42}").unwrap();
    assert_eq!(m["a"], json::Valor::Texto("oi \"mundo\"".to_string()));
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("8 registros por regra"), "{g}");
    assert!(g.contains("backup-diario"), "{g}");
    assert!(g.contains("ÍNTEGRO"), "{g}");
}

#[test]
fn cli_demo_version_e_verificar_exemplo() {
    let bin = env!("CARGO_BIN_EXE_ara679");
    let versao = Command::new(bin).arg("--version").output().unwrap();
    assert!(versao.status.success());
    assert_eq!(String::from_utf8_lossy(&versao.stdout).trim(), "ara679 1.0.0");

    let ajuda = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&ajuda.stdout).contains("verificar"));

    let exemplo = format!("{}/exemplo/trilha.jsonl", env!("CARGO_MANIFEST_DIR"));
    let verificar = Command::new(bin)
        .args(["verificar", &exemplo])
        .output()
        .unwrap();
    assert!(verificar.status.success(), "{}", String::from_utf8_lossy(&verificar.stdout));
    assert!(String::from_utf8_lossy(&verificar.stdout).contains("trilha íntegra: 8 registro(s)"));

    let consultar = Command::new(bin)
        .args(["consultar", "--quem", "robo-backup", &exemplo])
        .output()
        .unwrap();
    let saida = String::from_utf8_lossy(&consultar.stdout);
    assert!(saida.contains("3 registro(s) na consulta"), "{saida}");
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn servidor_health_demo_auditar_e_pagina() {
    let porta = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let filho = Command::new(env!("CARGO_BIN_EXE_ara679"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);

    let limite = Instant::now() + Duration::from_secs(10);
    loop {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            break;
        }
        assert!(Instant::now() < limite, "servidor não subiu");
        std::thread::sleep(Duration::from_millis(50));
    }

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(
        health.ends_with("{\"ok\":true,\"agente\":\"ara679\",\"porta\":6790}"),
        "{health}"
    );

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("Livro de Auditoria"), "página sem o livro");
    assert!(pagina.contains("/api/auditar"));

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(demo.contains("\"total\":8"), "{demo}");
    assert!(demo.contains("\"primeiro_quebrado\":5"), "{demo}");

    let corpo = nucleo::DEMO_JSONL;
    let post = pedir(
        porta,
        &format!(
            "POST /api/auditar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("\"integro\":true"), "{post}");
    assert!(post.contains("\"por_ator\""), "{post}");

    let erro = pedir(
        porta,
        "POST /api/auditar HTTP/1.1\r\nHost: x\r\nContent-Length: 4\r\nConnection: close\r\n\r\nlixo",
    );
    assert!(erro.contains("400 Bad Request"), "{erro}");
}
