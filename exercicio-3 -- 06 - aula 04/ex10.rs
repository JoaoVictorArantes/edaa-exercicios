fn merge_sort(lista: &[i32]) -> Vec<i32> {
    let n = lista.len();
    if n <= 1 {
        return lista.to_vec();
    }

    let meio = n / 2;
    let esquerda = merge_sort(&lista[..meio]);
    let direita = merge_sort(&lista[meio..]);

    let mut resultado = Vec::with_capacity(n);
    let (mut i, mut j) = (0, 0);

    while i < esquerda.len() && j < direita.len() {
        if esquerda[i] <= direita[j] {
            resultado.push(esquerda[i]);
            i += 1;
        } else {
            resultado.push(direita[j]);
            j += 1;
        }
    }
    resultado.extend_from_slice(&esquerda[i..]);
    resultado.extend_from_slice(&direita[j..]);
    resultado
}

// A complexidade deste código é O(n log n) porque o algoritmo divide a lista em metades logaritmicamente e cada nível de divisão requer uma operação linear para mesclar as sublistas.