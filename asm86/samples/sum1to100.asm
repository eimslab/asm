; 计算 1 + 2 + ... + 100 = 5050
; (对应 xlang 的 test001 / test002 / test003)
.model small
.stack 100h
.data
    msg  db "  1 + 2 + ... + 100 = ", 0

.code
start:
    mov ax, @data
    mov ds, ax

    mov cx, 100          ; 计数 100 次
    mov ax, 0            ; 累加和
    mov bx, 1            ; 当前项

sum_loop:
    add ax, bx           ; sum += i
    inc bx               ; i++
    dec cx               ; cx--
    jnz sum_loop         ; cx <> 0 继续

    mov dx, offset msg
    call WriteString     ; 输出提示
    call WriteInt        ; 输出 ax 中的和 (5050)
    call Crlf            ; 换行

    mov ah, 4ch          ; DOS 功能: 程序结束
    int 21h

end start
