def busca_binaria(lista, alvo):
    esquerda, direita = 0, len(lista) - 1 # O(1)
    while esquerda <= direita:            # O(log n)
        meio = (esquerda + direita) // 2  # O(1)
        if lista[meio] == alvo:           # O(1)
            return meio
        elif lista[meio] < alvo:          # O(1)
            esquerda = meio + 1
        else:                             # O(1)
            direita = meio - 1
    return -1                             # O(1)

#a busca binária divide o problema pela metade a cada iteração.
#Quando você tem um conjunto de dados ordenado e descarta metade das opções a cada passo, 
#você reduz o espaço de busca drasticamente. O número de vezes que você precisa dividir n por 2 até chegar a 1 é exatamente a definição de logaritmo na base 2: log_2(n).
