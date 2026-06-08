fn busca_binaria(lista: &[i32], alvo: i32) -> Option<usize> {
    let mut esquerda = 0;
    let mut direita = lista.len() as isize - 1;

    while esquerda <= direita {
        let meio = esquerda + (direita - esquerda) / 2;
        
        if lista[meio as usize] == alvo {
            return Some(meio as usize);
        } else if lista[meio as usize] < alvo {
            esquerda = meio + 1;
        } else {
            direita = meio - 1;
        }
    }
    None
}
// A complexidade deste código é O(log n) porque a cada iteração o algoritmo reduz pela metade o número de elementos a serem verificados.
