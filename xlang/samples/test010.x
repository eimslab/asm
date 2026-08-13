	mov ds, 0
	mov ax, "Please input 10 numbers: "
	push ax
	int 10
	int 11

	mov cx, -10
loop1:
	mov ax, "No "
	mov bx, cx
	add bx, 11
	add ax, bx
	add ax, ": "
	push ax
	int 10
	int 2
	dec bx
	pop [bx]
	mov ds, 10
	mov [bx], 1
	mov ds, 0

	inc cx
	jnc loop1


	mov cx, -10
loop2:
	mov dx, cx
	mov ax, cx
	add ax, 10
	mov bx, 0
loop3:
	cmp [ax], [bx]
	cmp flag, -1
	mov cx, flag
	dec cx
	jnc sortadd
sortadded:
	inc bx
	mov cx, bx
	add cx, -10
	jnc loop3

	mov cx, dx
	inc cx
	jnc loop2

	jmp end
sortadd:
	mov ds, 10
	add [ax], 1
	mov ds, 0
	jmp sortadded


end:
	push "------------------------"
	int 10
	int 11
	push "No Num      名次"
	int 10
	int 11
	push "------------------------"
	int 10
	int 11

	mov cx, -10
loop4:
	mov ax, cx
	add ax, 10
	mov bx, ax
	add bx, 1
	mov dx, ""
	add dx, bx
	add dx, "  "
	add dx, [ax]
	add dx, "       "
	mov ds, 10
	add dx, [ax]
	mov ds, 0
	push dx
	int 10
	int 11

	inc cx
	jnc loop4
	int 11
