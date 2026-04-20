use screenshots::Screen;
use std::process::Command;
use std::time::{Duration, Instant};
use std::{thread, fs};

fn separador(char: &str, tamanho: usize) -> String {
    char.repeat(tamanho)
}

fn caixa(titulo: &str, conteudo: &str, largura: usize) {
    let borda = separador("─", largura - 2);
    println!("┌{}┐", borda);

    let titulo_pad = format!(" {} ", titulo);
    let espaco = largura.saturating_sub(titulo_pad.len() + 2);
    let esq = espaco / 2;
    let dir = espaco - esq;
    println!("│{}{}{} │", " ".repeat(esq), titulo_pad, " ".repeat(dir.saturating_sub(1)));

    println!("├{}┤", borda);

    for linha in conteudo.lines() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let chunks = quebrar_linha(linha, largura - 4);
        for chunk in chunks {
            let espaco_dir = largura.saturating_sub(chunk.chars().count() + 4);
            println!("│ {}{} │", chunk, " ".repeat(espaco_dir));
        }
    }

    println!("└{}┘", borda);
}

fn quebrar_linha(texto: &str, max: usize) -> Vec<String> {
    if texto.chars().count() <= max {
        return vec![texto.to_string()];
    }
    let mut resultado = Vec::new();
    let mut atual = String::new();
    for palavra in texto.split_whitespace() {
        if atual.chars().count() + palavra.chars().count() + 1 > max {
            if !atual.is_empty() {
                resultado.push(atual.trim().to_string());
                atual = String::new();
            }
        }
        if !atual.is_empty() {
            atual.push(' ');
        }
        atual.push_str(palavra);
    }
    if !atual.is_empty() {
        resultado.push(atual.trim().to_string());
    }
    resultado
}

fn traduzir_para_portugues(texto: &str) -> Result<String, String> {
    let texto_limpo = texto.trim();
    if texto_limpo.is_empty() {
        return Ok(String::new());
    }

    let texto_encoded = urlencoding::encode(texto_limpo);
    let url = format!(
        "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl=pt&dt=t&q={}",
        texto_encoded
    );

    let resposta = reqwest::blocking::get(&url)
        .map_err(|e| format!("Erro na requisição: {}", e))?;

    let json: serde_json::Value = resposta.json()
        .map_err(|e| format!("Erro ao parsear JSON: {}", e))?;

    let mut traducao = String::new();
    if let Some(partes) = json[0].as_array() {
        for parte in partes {
            if let Some(trecho) = parte[0].as_str() {
                traducao.push_str(trecho);
            }
        }
    }

    if traducao.is_empty() {
        Err("Não foi possível extrair a tradução.".to_string())
    } else {
        Ok(traducao)
    }
}

fn main() {
    const LARGURA: usize = 60;
    let borda = separador("═", LARGURA);

    println!();
    println!("╔{}╗", borda);
    println!("║{:^width$}║", " TRADUTOR DE TELA v1.0 ", width = LARGURA);
    println!("╚{}╝", borda);
    println!();

    for i in (1..=5).rev() {
        print!("\r  ⏳ Capturando em {}s...  ", i);
        use std::io::Write;
        std::io::stdout().flush().ok();
        thread::sleep(Duration::from_secs(1));
    }
    println!("\r  📸 Capturando tela...    ");
    println!();

    let inicio = Instant::now();

    let screens = Screen::all().expect("Erro ao listar monitores");
    let screen = screens[0];
    let image = screen.capture().expect("Erro ao capturar tela");
    image.save("scan.png").unwrap();

    println!("  ✔ Tela capturada  ({} x {} px)", screen.display_info.width, screen.display_info.height);

    let output = Command::new("tesseract")
        .arg("scan.png")
        .arg("output")
        .arg("-l")
        .arg("eng")
        .output();

    match output {
        Err(_) => {
            println!();
            println!("  ✘ ERRO: Tesseract não encontrado no PATH.");
            println!("    Instale em: C:\\Program Files\\Tesseract-OCR");
            println!("    e adicione à variável de ambiente PATH.");
            println!();
        }
        Ok(_) => {
            if let Ok(texto) = fs::read_to_string("output.txt") {
                let texto = texto.trim().to_string();

                if texto.is_empty() {
                    println!("  ⚠ Nenhum texto detectado na tela.");
                } else {
                    println!("  ✔ OCR concluído");

                    println!();
                    caixa("TEXTO ORIGINAL (EN)", &texto, LARGURA + 2);
                    println!();

                    print!("  🌐 Traduzindo para o Português...");
                    use std::io::Write;
                    std::io::stdout().flush().ok();

                    match traduzir_para_portugues(&texto) {
                        Ok(traducao) if !traducao.is_empty() => {
                            println!(" ✔");
                            println!();
                            caixa("TRADUÇÃO (PT-BR)", &traducao, LARGURA + 2);
                        }
                        Ok(_) => {
                            println!(" ⚠");
                            println!("  Tradução vazia retornada.");
                        }
                        Err(e) => {
                            println!(" ✘");
                            println!("  Erro: {}", e);
                            println!("  Verifique sua conexão com a internet.");
                        }
                    }
                }

                let _ = fs::remove_file("output.txt");
            }
        }
    }

    let _ = fs::remove_file("scan.png");

    let tempo = inicio.elapsed();
    println!();
    println!("  ⏱  Concluído em {:.1}s", tempo.as_secs_f64());
    println!();
}
