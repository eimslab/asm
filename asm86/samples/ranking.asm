; 排名/最值：读入 10 个整数，输出全部数字、最大值、最小值。
; (对应 xlang 的 test011)
.model small
.stack 100h
.data
    prompt db "  Please input 10 numbers: ", 0
    nums   db "  numbers: ", 0
    maxs   db "  max: ", 0
    mins   db "  min: ", 0
    sep    db ", ", 0
    arr    dw 10 dup(0)

.code
start:
    mov ax, @data
    mov ds, ax

    mov dx, offset prompt
    call WriteString
    call Crlf

    ; ---- 读入 10 个数 ----
    mov bx, 0
    mov cx, 10
read_loop:
    call ReadInt            ; -> ax
    mov [arr+bx], ax
    add bx, 2
    loop read_loop
    call Crlf

    ; ---- 求最大/最小（有符号）----
    mov si, [arr]           ; si = max
    mov di, [arr]           ; di = min
    mov bx, 2
    mov cx, 9
scan:
    mov ax, [arr+bx]
    cmp ax, si
    jle chk_min
    mov si, ax              ; 新最大
chk_min:
    cmp ax, di
    jge scan_next
    mov di, ax              ; 新最小
scan_next:
    add bx, 2
    loop scan

    ; ---- 输出全部数字 ----
    mov dx, offset nums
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

    ; ---- 输出 max / min ----
    mov dx, offset maxs
    call WriteString
    mov ax, si
    call WriteInt
    call Crlf

    mov dx, offset mins
    call WriteString
    mov ax, di
    call WriteInt
    call Crlf

    mov ah, 4ch
    int 21h

end start
