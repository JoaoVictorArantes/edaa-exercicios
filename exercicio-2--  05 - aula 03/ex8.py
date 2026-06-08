def ordenacao_bolha(lista):
    n = len(lista)
    # Loop externo: executa n vezes
    for i in range(n):
        # Loop interno: executa (n - i - 1) vezes
        for j in range(0, n - i - 1):
            # Comparação e troca: O(1)
            if lista[j] > lista[j + 1]:
                lista[j], lista[j + 1] = lista[j + 1], lista[j]
    return lista

# A complexidade deste código é O(n^2) devido aos loops aninhados.