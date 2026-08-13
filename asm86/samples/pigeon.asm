; 鸽子繁殖：一对鸽子，从第 3 个月起每月繁殖一对，求第 24 个月末共有多少对鸽子。
; (对应 xlang 的 test004 / test005 / test006)
;   本质即 Fibonacci 数列：对数 = fib(24) = 46368
.model small
.stack 100h
.data
    msg db "  鸽子数量: ", 0

.code
start:
    mov ax, @data
    mov ds, ax

    mov cx, 24              ; 月份
    sub cx, 2               ; 已知前两个月，还需迭代 22 次
    mov ax, 1               ; f(1)
    mov bx, 1               ; f(2)
fib:
    mov dx, ax
    add dx, bx              ; dx = f(n) = f(n-1) + f(n-2)
    mov ax, bx
    mov bx, dx
    dec cx
    jnz fib

    ; bx = fib(24) = 46368
    mov dx, offset msg
    call WriteString
    mov ax, bx
    call WriteDec           ; 无符号输出（46368 超出有符号 16 位范围）
    call Crlf

    mov ah, 4ch
    int 21h

end start
