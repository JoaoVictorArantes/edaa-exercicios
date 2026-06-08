fn inverter_vetor(vetor: &mut Vec<i32>) {
    let mut pilha = Vec::new();

    // 1. Remove tudo do vetor original e coloca na pilha
    while let Some(elemento) = vetor.pop() {
        pilha.push(elemento);
    }

    // 2. Transfere tudo da pilha de volta para o vetor
    // Como a pilha inverteu a ordem, o vetor ficará invertido
    while let Some(elemento) = pilha.pop() {
        vetor.push(elemento);
    }
}

fn main() {
    let mut meu_vetor = vec![1, 2, 3, 4, 5];
    inverter_vetor(&mut meu_vetor);
    println!("{:?}", meu_vetor); // Saída: [5, 4, 3, 2, 1]
}