#!/usr/bin/env python3
import os
from PIL import Image

# Create a simple 32x32 blue square image
img = Image.new('RGB', (32, 32), color='blue')

# Add a white square in the center
for x in range(8, 24):
    for y in range(8, 24):
        img.putpixel((x, y), (255, 255, 255))

# Save as ICO
img.save('icon.ico', format='ICO', sizes=[(32, 32)])
print("Created valid icon.ico")