use std::time::Instant;
/// Busca sequencial que retorna TODOS os índices onde o alvo aparece
fn buscar_todas_ocorrencias(vetor: &[&str], alvo: &str) -> (Vec<usize>, usize) {
    let mut operacoes = 0;
    let mut indices = Vec::new(); // Vetor para guardar as posições encontradas

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            indices.push(i); // Adiciona o índice encontrado
        }
    }

    (indices, operacoes)
}
/// Busca sequencial com interrupção antecipada
fn busca_sequencial_interrompida(vetor: &[&str], alvo: &str) -> (Option<usize>, usize) {
    let mut operacoes = 0;
    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            return (Some(i), operacoes);
        }
    }

    (None, operacoes)
}
/// Gera um vetor de strings com algumas repetições para teste
fn gerar_vetor_com_repeticoes(tamanho: usize) -> Vec<String> {
    (1..=tamanho).map(|i| {
        if i % 100 == 0 { "busca".to_string() } // Insere "busca" a cada 100 elementos
        else { format!("item_{}", i) }
    }).collect()
}
/// Executa experimento comparativo entre os dois algoritmos
fn executar_experimento(tamanho: usize, alvo: &str) {
    let vetor = gerar_vetor(tamanho);

    println!("\n{}", "=".repeat(60));
    println!("Tamanho do vetor: {}", tamanho);
    println!("Elemento procurado: {}", alvo);
    println!("{}", "-".repeat(60));

    // Busca Sequencial Simples
    let inicio = Instant::now();
    let (resultado1, ops1) = busca_sequencial_simples(&vetor, alvo);
    let tempo1 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL SIMPLES:");
    println!(" Resultado: {:?}", resultado1);
    println!(" Operações: {}", ops1);
    println!(" Tempo: {:?}", tempo1);

    // Busca Sequencial com Interrupção
    let inicio = Instant::now();
    let (resultado2, ops2) = busca_sequencial_interrompida(&vetor, alvo);
    let tempo2 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL COM INTERRUPÇÃO:");
    println!(" Resultado: {:?}", resultado2);
    println!(" Operações: {}", ops2);
    println!(" Tempo: {:?}", tempo2);

    // Análise Comparativa
    println!("\n📊 ANÁLISE COMPARATIVA:");
    println!(" Diferença de operações: {} operações", ops1.saturating_sub(ops2));
    if tempo1 > tempo2 {
        println!(" Algoritmo com interrupção foi mais rápido");
    } else if tempo2 > tempo1 {
        println!(
            " Algoritmo simples foi mais rápido (provavelmente devido à
✦ 4 / 7 ✦© Professor Alexandre Montanha
variação)"
        );
    } else {
        println!(" Tempos praticamente iguais");
    }
    println!("{}", "=".repeat(60));
}
fn main() {
    let dados = gerar_vetor_com_repeticoes(1_000);
    let vetor_refs: Vec<&str> = dados.iter().map(|s| s.as_str()).collect();

    let alvo = "busca";
    let (indices, ops) = buscar_todas_ocorrencias(&vetor_refs, alvo);

    println!("🔍 BUSCA: '{}'", alvo);
    println!("Operações realizadas: {}", ops);
    println!("Total de ocorrências: {}", indices.len());
    println!("Posições encontradas: {:?}", indices);
}
}
fn experimento_buscas_multiplas(tamanho: usize, num_buscas: usize) {
    let vetor = gerar_vetor(tamanho);

    // Busca Simples
    let inicio = Instant::now();
    for _ in 0..num_buscas {
        let _ = busca_sequencial_simples(&vetor, 5);
    }
    let tempo_simples = inicio.elapsed();

    // Busca com Interrupção
    let inicio = Instant::now();
    for _ in 0..num_buscas {
        let _ = busca_sequencial_interrompida(&vetor, 5);
    }
    let tempo_interrupcao = inicio.elapsed();

    println!("\n{} buscas em vetor de tamanho {}:", num_buscas, tamanho);
    println!(" Simples: {:?}", tempo_simples);
    println!(" Interrupção: {:?}", tempo_interrupcao);
}
