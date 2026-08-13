; 斐波那契数列：读入 N，输出 Fibonacci(N)
; (对应 xlang 的 test009)
;   N=1 -> 1, N=2 -> 1, N=3 -> 2, N=10 -> 55, ...
.model small
.stack 100h
.data
    prompt db "  Input N: ", 0
    result db "  Fibonacci(N) = ", 0

.code
start:
    mov ax, @data
    mov ds, ax

    mov dx, offset prompt
    call WriteString
    call ReadInt            ; 读入 N -> ax
    mov cx, ax              ; cx = N

    mov ax, 1               ; f(1)
    mov bx, 0               ; f(0)
fib_loop:
    mov dx, ax
    add ax, bx              ; ax = f(k) + f(k-1)
    mov bx, dx              ; bx = 旧的 ax
    dec cx
    jnz fib_loop

    mov dx, offset result
    call WriteString
    mov ax, bx              ; bx = Fibonacci(N)
    call WriteInt
    call Crlf

    mov ah, 4ch
    int 21h

end start
