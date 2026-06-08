fn ordenacao_bolha(lista: &mut [i32]) -> &mut [i32] {
    let n = lista.len();
    for i in 0..n {
        for j in 0..(n - i - 1) {
            if lista[j] > lista[j + 1] {
                lista.swap(j, j + 1);
            }
        }
    }
    lista
}
// A complexidade deste código é O(n^2) devido aos dois loops aninhados que percorrem a lista, onde o número de comparações e trocas cresce quadraticamente com o tamanho da lista.