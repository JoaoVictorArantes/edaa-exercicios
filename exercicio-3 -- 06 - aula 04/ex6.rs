fn potencias_de_dois(n: i32) {
    let mut i = 1;
    while i < n {
        println!("{}", i);
        i *= 2;
    }
}
// A complexidade deste código é O(log n) porque a cada iteração o valor de i é multiplicado por 2, o que reduz o número de iterações necessárias para alcançar ou ultrapassar n.