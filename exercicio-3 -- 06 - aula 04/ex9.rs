fn produto_de_matrizes(a: &Vec<Vec<i32>>, b: &Vec<Vec<i32>>, n: usize) -> Vec<Vec<i32>> {
    let mut c = vec![vec![0; n]; n];

    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                c[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    c
}
// A complexidade deste código é O(n^3) devido aos três loops aninhados que percorrem as matrizes, onde o número de operações cresce cubicamente com o tamanho das matrizes.