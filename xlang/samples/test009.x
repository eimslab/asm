	int 2
	pop cx
 
	mov ax, 1
	mov bx, 0
 
loop1:
	mov dx, ax
	add ax, bx
	mov bx, dx
	dec cx
	jnc loop1
 
	push bx
	int 10
