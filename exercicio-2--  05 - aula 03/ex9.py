def produto_de_matrizes(A, B, n):
    C = [[0] * n for _ in range(n)] # O(n^2) para inicializar
    for i in range(n):              # O(n)
        for j in range(n):          # O(n)
            for k in range(n):      # O(n)
                C[i][j] += A[i][k] * B[k][j] # O(1)
    return C

# A complexidade deste código é O(n^3) devido aos três loops aninhados.