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

	inc cx
	jnc loop1


	mov cx, -9
loop2:
	mov dx, cx
	mov ax, cx
	add ax, 9
	mov bx, ax
	inc bx
loop3:
	cmp [ax], [bx]
	mov cx, flag
	inc cx
	jnc swapping
swapped:
	inc bx
	mov cx, bx
	add cx, -10
	jnc loop3

	mov cx, dx
	inc cx
	jnc loop2

	jmp end
swapping:
	push [ax]
	push [bx]
	pop [ax]
	pop [bx]
	jmp swapped


end:
	push "Sorted result: "
	int 10

	mov cx, -10
loop4:
	mov ax, cx
	add ax, 10
	push [ax]
	int 10
	push ", "
	int 10
	inc cx
	jnc loop4
	int 11