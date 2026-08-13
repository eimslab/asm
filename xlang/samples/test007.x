	mov ds, 0
	mov [0], 5

	mov cx, [0]
	mul cx, -1

loop:
	mov [1], " "
	mov [2], "*"
	mov ax, cx
	add ax, [0]
	add ax, 1

	mov bx, [0]
	sub bx, ax
	mul [1], bx

	mul ax, 2
	sub ax, 1
	mul [2], ax

	push [2]
	push [1]
	int 10
	int 10
	int 11

	inc cx
	jnc loop
