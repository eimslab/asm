; 冒泡排序：读入 10 个整数，升序排序后输出。
; (对应 xlang 的 test008)
.model small
.stack 100h
.data
    prompt db "  Please input 10 numbers: ", 0
    no     db "  No ", 0
    colon  db ": ", 0
    sorted db "  Sorted result: ", 0
    sep    db ", ", 0
    arr    dw 10 dup(0)

.code
start:
    mov ax, @data
    mov ds, ax

    mov dx, offset prompt
    call WriteString
    call Crlf

    ; ---- 读入 10 个数到 arr ----
    mov bx, 0               ; 字节下标
    mov cx, 10
    mov si, 1               ; 序号
read_loop:
    mov dx, offset no
    call WriteString
    mov ax, si
    call WriteInt
    mov dx, offset colon
    call WriteString
    call ReadInt            ; -> ax
    mov [arr+bx], ax
    add bx, 2
    inc si
    loop read_loop
    call Crlf

    ; ---- 冒泡排序（升序）----
    mov cx, 10
    dec cx                  ; n-1 趟
outer:
    mov dx, cx              ; 本趟比较次数
    mov bx, 0
inner:
    mov ax, [arr+bx]
    cmp ax, [arr+bx+2]
    jle no_swap
    ; 交换 arr[i] 与 arr[i+1]
    mov si, [arr+bx]
    mov di, [arr+bx+2]
    mov [arr+bx], di
    mov [arr+bx+2], si
no_swap:
    add bx, 2
    dec dx
    jnz inner
    loop outer

    ; ---- 输出 ----
    mov dx, offset sorted
    call WriteString
    mov bx, 0
    mov cx, 10
print_loop:
    mov ax, [arr+bx]
    call WriteInt
    cmp cx, 1
    je skip_sep
    mov dx, offset sep
    call WriteString
skip_sep:
    add bx, 2
    loop print_loop
    call Crlf

    mov ah, 4ch
    int 21h

end start
