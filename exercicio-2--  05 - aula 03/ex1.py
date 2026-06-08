def verificar_primeiro(lista):
    # 1. Acesso ao tamanho da lista: O(1)
    if len(lista) == 0:
        # 2. Retorno imediato: O(1)
        return None
    # 3. Retorno do valor: O(1)
    return lista[0] 

# A complexidade é O(1) porque o tempo de execução do código não escala com o tamanho da entrada.
# Independentemente de a lista ter 1 elemento ou 1 bilhão de elementos, o número de operações que o
#  processador precisa realizar permanece o mesmo.