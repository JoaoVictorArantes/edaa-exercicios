def imprimir_pares_e_soma(lista):
    # Bloco 1: O(n) - Percorre a lista uma vez
    for i in range(len(lista)):
        print(lista[i])

    # Bloco 2: O(n^2) - Loops aninhados percorrem a lista n * n vezes
    for i in range(len(lista)):
        for j in range(len(lista)):
            print(lista[i], lista[j])

#A complexidade deste código é O(n^2).
# Mesmo que o código tenha dois blocos distintos, em análise de complexidade,
#  focamos no termo de maior crescimento (o que domina o tempo de execução conforme $n$ aumenta).
