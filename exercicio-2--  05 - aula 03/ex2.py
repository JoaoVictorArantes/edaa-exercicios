def somar_lista(lista):
    total = 0               # 1. Atribuição simples: O(1)
    for numero in lista:    # 2. O loop repete n vezes: O(n)
        total += numero     # 3. Operação interna (soma): O(1)
    return total            # 4. Retorno: O(1)

#este algoritmo precisa "visitar" cada item para realizar o cálculo. 
# O tempo de execução cresce proporcionalmente ao tamanho da lista: 
# se a lista dobrar de tamanho, o tempo para somá-la também dobrará.   
