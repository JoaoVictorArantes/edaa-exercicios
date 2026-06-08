fn mesclar_manual(v1: &[i32], v2: &[i32]) -> Vec<i32> {
    let mut resultado = Vec::with_capacity(v1.len() + v2.len());
    let (mut i, mut j) = (0, 0);

    // Comparação passo a passo
    while i < v1.len() && j < v2.len() {
        if v1[i] <= v2[j] {
            resultado.push(v1[i]);
            i += 1;
        } else {
            resultado.push(v2[j]);
            j += 1;
        }
    }

    // Adiciona o que sobrou (um dos lados pode ter ficado vazio)
    resultado.extend(&v1[i..]);
    resultado.extend(&v2[j..]);

    resultado
}
// A complexidade deste código é O(n + m) onde n e m são os tamanhos dos vetores v1 e v2, respectivamente, porque percorre ambos os vetores uma única vez para mesclá-los.

