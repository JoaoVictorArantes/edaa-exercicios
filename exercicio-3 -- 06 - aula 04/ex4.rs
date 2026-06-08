fn pares_com_soma(lista: &[i32], alvo: i32) {
    let n = lista.len();
    for i in 0..n {
        for j in (i + 1)..n {
            if lista[i] + lista[j] == alvo {
                println!("{} {}", lista[i], lista[j]);
            }
        }
    }
}
// A complexidade deste código é O(n^2) devido aos dois loops aninhados que percorrem a lista.