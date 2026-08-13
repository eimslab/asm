	mov cx, 100
	mov ax, 0
	mov bx, 1
	
loop:
	add ax, bx
	inc bx
	dec cx
	jnc loop

	push "  1 + 2 + ... + 100 = "
	int 10
	push ax
	int 10
	int 11
