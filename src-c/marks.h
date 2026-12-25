/* VXT's page markers (tools/skin_post.py paints the same): colours no other L'Cronx overlay plugin uses */
#pragma once
#define PAGE_MARK_R0 34
#define PAGE_MARK_STEP 14
#define PAGE_MARK_G 77
#define PAGE_MARK_B 135
static const uint8_t MARK_TL[3][3] = {{77, 51, 135}, {135, 77, 51}, {51, 135, 77}};
static const uint8_t MARK_BR[3][3] = {{135, 51, 77}, {77, 135, 51}, {51, 77, 135}};
#define ID_X 4      /* the instance patch: 8 x 8 page pixels */
#define ID_Y 0
#define ID_R 16
#define ID_B 26
#define ID_G0 12
#define ID_STEP 10
