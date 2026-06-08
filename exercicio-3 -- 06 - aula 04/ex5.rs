fn imprimir_pares_e_soma(lista: &[i32]) {
    // Bloco 1: O(n)
    for &elemento in lista {
        println!("{}", elemento);
    }

    // Bloco 2: O(n^2)
    for &i in lista {
        for &j in lista {
            println!("{} {}", i, j);
        }
    }
}
// A complexidade total deste código é O(n^2) devido ao segundo bloco, que domina a complexidade geral do algoritmo.