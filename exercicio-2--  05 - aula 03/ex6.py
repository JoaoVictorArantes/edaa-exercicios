def potencias_de_dois(n):
    i = 1
    # O número de vezes que o loop roda é o expoente x tal que 2^x = n
    while i < n:        
        print(i)
        i *= 2          # A cada passo, multiplicamos por 2
# A complexidade deste código é O(log n), pois o loop é executado log_2(n) vezes.