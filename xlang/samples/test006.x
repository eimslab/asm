# 一对鸽子，从第三个月开始每月繁殖一对鸽子，24个月结束时，共有多少只鸽子。
# 尽量短小的写法

	mov ax, 1
	mov bx, 1
	mov cx, 11

loop1:
	dec cx
	add ax, bx
	add bx, ax
	jnc loop1
	push bx
	int 10
