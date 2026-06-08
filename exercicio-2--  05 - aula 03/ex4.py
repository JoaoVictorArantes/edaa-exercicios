def pares_com_soma(lista, alvo):
    # Loop externo: executa n vezes
    for i in range(len(lista)): 
        # Loop interno: executa aproximadamente n vezes para cada i
        for j in range(i + 1, len(lista)):
            # Operação de tempo constante: O(1)
            if lista[i] + lista[j] == alvo:
                print(lista[i], lista[j])
# Este código utiliza loops aninhados (um dentro do outro). 
# Para cada elemento da lista principal, o código percorre novamente a lista (ou parte dela)
#  para verificar as combinações.
