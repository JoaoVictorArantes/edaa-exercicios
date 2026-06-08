fn remover_pares(vetor: &mut Vec<i32>) {
    let mut proximo_impar = 0;

    for i in 0..vetor.len() {
        if vetor[i] % 2 != 0 {
            vetor[proximo_impar] = vetor[i];
            proximo_impar += 1;
        }
    }
    
    // Removemos os elementos que sobraram no final
    vetor.truncate(proximo_impar);
}

fn main() {
    let mut numeros = vec![1, 2, 3, 4, 5, 6];
    remover_pares(&mut numeros);
    println!("{:?}", numeros); // Saída: [1, 3, 5]
}

// A complexidade deste código é O(n) porque percorre o vetor uma única vez para remover os números pares, onde n é o tamanho do vetor.