fn verificar_primeiro(lista: &[i32]) -> Option<i32> {
    if lista.is_empty() {
        return None;
    }
    Some(lista[0])
}
// A complexidade é O(1) porque o tempo de execução do código não escala com o tamanho da entrada.