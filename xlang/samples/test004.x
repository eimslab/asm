# 一对鸽子，从第三个月开始每月繁殖一对鸽子，24个月结束时，共有多少只鸽子。

	mov dx, 0
	mov cx, 2

loop1:
	mov ax, 0
	mov bx, 1

	mov dx, ax
	add dx, bx
	mov ax, bx
	mov bx, dx

	dec cx
	jnc loop1

	mov cx, 22

loop2:
	mov dx, ax
	add dx, bx
	mov ax, bx
	mov bx, dx

	dec cx
	jnc loop2

	push dx
	push "  鸽子数量: "
	int 10
	int 10
