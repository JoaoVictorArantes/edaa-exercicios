use std::collections::HashMap;

fn contar_frequencias(lista: &Vec<char>) -> HashMap<char, usize> {
    let mut contagem = HashMap::new();

    // Iteração solicitada usando for x in &vec
    for letra in lista {
        // Se a letra já existe no mapa, incrementa; se não, insere 1
        let contador = contagem.entry(*letra).or_insert(0);
        *contador += 1;
    }

    contagem
}

fn main() {
    let frase = vec!['r', 'u', 's', 't', ' ', 'e', ' ', 'f', 'a', 's', 't'];
    let resultado = contar_frequencias(&frase);

    for (letra, qtd) in &resultado {
        println!("A letra '{}' aparece {} vez(es)", letra, qtd);
    }
}

// A complexidade deste código é O(n) porque percorre a lista de caracteres uma única vez para contar as frequências, onde n é o tamanho da lista.