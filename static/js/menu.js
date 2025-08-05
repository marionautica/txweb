// Menu management JavaScript
class MenuManager {
    constructor() {
        this.menuItems = [
            // Mexican Items
            {
                id: 1,
                name: "Tacos al Pastor",
                description: "Marinated pork with pineapple, onions, and cilantro on corn tortillas",
                price: 12.99,
                category: "mexican",
                image: "🌮",
                tags: ["spicy", "popular"],
                active: true
            },
            {
                id: 2,
                name: "Chicken Quesadilla",
                description: "Grilled chicken with melted cheese, peppers, and onions",
                price: 10.99,
                category: "mexican",
                image: "🫔",
                tags: ["popular"],
                active: true
            },
            {
                id: 3,
                name: "Beef Burrito",
                description: "Seasoned ground beef with rice, beans, cheese, and salsa",
                price: 11.99,
                category: "mexican",
                image: "🌯",
                tags: ["hearty"],
                active: true
            },
            {
                id: 4,
                name: "Chicken Enchiladas",
                description: "Corn tortillas filled with chicken, topped with red sauce and cheese",
                price: 13.99,
                category: "mexican",
                image: "🫔",
                tags: ["traditional"],
                active: true
            },
            {
                id: 5,
                name: "Guacamole & Chips",
                description: "Fresh avocado dip with lime, cilantro, and tortilla chips",
                price: 8.99,
                category: "mexican",
                image: "🥑",
                tags: ["appetizer", "vegetarian"],
                active: true
            },
            
            // Pizza Items
            {
                id: 6,
                name: "Margherita Pizza",
                description: "Classic pizza with tomato sauce, mozzarella, and fresh basil",
                price: 14.99,
                category: "pizza",
                image: "🍕",
                tags: ["classic", "vegetarian"],
                active: true
            },
            {
                id: 7,
                name: "Pepperoni Pizza",
                description: "Traditional pepperoni with mozzarella cheese and tomato sauce",
                price: 16.99,
                category: "pizza",
                image: "🍕",
                tags: ["popular", "meat"],
                active: true
            },
            {
                id: 8,
                name: "Supreme Pizza",
                description: "Loaded with pepperoni, sausage, peppers, onions, and mushrooms",
                price: 19.99,
                category: "pizza",
                image: "🍕",
                tags: ["hearty", "meat"],
                active: true
            },
            {
                id: 9,
                name: "Hawaiian Pizza",
                description: "Ham and pineapple with mozzarella cheese",
                price: 17.99,
                category: "pizza",
                image: "🍕",
                tags: ["sweet", "meat"],
                active: true
            },
            {
                id: 10,
                name: "Vegetarian Pizza",
                description: "Bell peppers, mushrooms, onions, olives, and tomatoes",
                price: 15.99,
                category: "pizza",
                image: "🍕",
                tags: ["vegetarian", "healthy"],
                active: true
            },
            
            // Burger Items
            {
                id: 11,
                name: "Classic Cheeseburger",
                description: "Beef patty with cheddar cheese, lettuce, tomato, and onion",
                price: 12.99,
                category: "burgers",
                image: "🍔",
                tags: ["classic", "popular"],
                active: true
            },
            {
                id: 12,
                name: "Bacon BBQ Burger",
                description: "Beef patty with bacon, BBQ sauce, cheddar cheese, and onion rings",
                price: 15.99,
                category: "burgers",
                image: "🍔",
                tags: ["bacon", "bbq"],
                active: true
            },
            {
                id: 13,
                name: "Chicken Burger",
                description: "Grilled chicken breast with lettuce, tomato, and mayo",
                price: 13.99,
                category: "burgers",
                image: "🍔",
                tags: ["chicken", "healthy"],
                active: true
            },
            {
                id: 14,
                name: "Veggie Burger",
                description: "Plant-based patty with avocado, lettuce, tomato, and sprouts",
                price: 12.99,
                category: "burgers",
                image: "🍔",
                tags: ["vegetarian", "healthy"],
                active: true
            },
            {
                id: 15,
                name: "Double Cheeseburger",
                description: "Two beef patties with double cheese, lettuce, tomato, and pickles",
                price: 16.99,
                category: "burgers",
                image: "🍔",
                tags: ["hearty", "meat"],
                active: true
            },
            
            // Salvadoran Items
            {
                id: 16,
                name: "Pupusa de Queso",
                description: "Traditional corn tortilla stuffed with cheese, served with curtido",
                price: 3.99,
                category: "salvadoran",
                image: "🫓",
                tags: ["traditional", "vegetarian"],
                active: true
            },
            {
                id: 17,
                name: "Pupusa Revuelta",
                description: "Corn tortilla with cheese, beans, and pork, served with curtido",
                price: 4.99,
                category: "salvadoran",
                image: "🫓",
                tags: ["traditional", "popular"],
                active: true
            },
            {
                id: 18,
                name: "Platano Frito",
                description: "Fried plantains served with sour cream and beans",
                price: 7.99,
                category: "salvadoran",
                image: "🍌",
                tags: ["sweet", "side"],
                active: true
            },
            {
                id: 19,
                name: "Yuca Frita",
                description: "Fried cassava root served with curtido and tomato sauce",
                price: 6.99,
                category: "salvadoran",
                image: "🥔",
                tags: ["crispy", "side"],
                active: true
            },
            {
                id: 20,
                name: "Pollo Guisado",
                description: "Salvadoran-style stewed chicken with rice and beans",
                price: 14.99,
                category: "salvadoran",
                image: "🍗",
                tags: ["traditional", "hearty"],
                active: true
            }
        ];

        this.currentCategory = 'all';
        this.init();
    }

    init() {
        this.setupCategoryFilters();
        this.displayMenuItems();
        this.setupSearch();
    }

    setupCategoryFilters() {
        const categoryButtons = document.querySelectorAll('.menu-category');
        
        categoryButtons.forEach(button => {
            button.addEventListener('click', () => {
                // Remove active class from all buttons
                categoryButtons.forEach(btn => {
                    btn.classList.remove('active', 'bg-amber-600', 'text-white');
                    btn.classList.add('bg-gray-100', 'text-gray-700');
                });
                
                // Add active class to clicked button
                button.classList.add('active', 'bg-amber-600', 'text-white');
                button.classList.remove('bg-gray-100', 'text-gray-700');
                
                // Update current category and display items
                this.currentCategory = button.dataset.category;
                this.displayMenuItems();
            });
        });
    }

    setupSearch() {
        // Add search functionality if needed
        const searchInput = document.getElementById('menu-search');
        if (searchInput) {
            searchInput.addEventListener('input', (e) => {
                this.searchItems(e.target.value);
            });
        }
    }

    displayMenuItems() {
        const menuContainer = document.getElementById('menu-items');
        
        // Filter items based on current category
        const filteredItems = this.currentCategory === 'all' 
            ? this.menuItems.filter(item => item.active)
            : this.menuItems.filter(item => item.active && item.category === this.currentCategory);

        // Clear container
        menuContainer.innerHTML = '';

        // Display filtered items
        filteredItems.forEach(item => {
            const itemElement = this.createMenuItemElement(item);
            menuContainer.appendChild(itemElement);
        });

        // Add animation
        this.animateMenuItems();
    }

    createMenuItemElement(item) {
        const itemDiv = document.createElement('div');
        itemDiv.className = 'menu-item bg-white rounded-lg shadow-lg overflow-hidden hover:shadow-xl transition-all duration-300 transform hover:-translate-y-1';
        
        itemDiv.innerHTML = `
            <div class="aspect-w-16 aspect-h-12 bg-gradient-to-br from-amber-400 to-orange-500 flex items-center justify-center">
                <span class="text-6xl">${item.image}</span>
            </div>
            <div class="p-6">
                <div class="flex justify-between items-start mb-2">
                    <h3 class="text-xl font-semibold text-gray-900">${item.name}</h3>
                    <span class="text-xl font-bold text-amber-600">${window.app.formatCurrency(item.price)}</span>
                </div>
                <p class="text-gray-600 mb-4 text-sm leading-relaxed">${item.description}</p>
                <div class="flex flex-wrap gap-2 mb-4">
                    ${item.tags.map(tag => `
                        <span class="px-2 py-1 bg-amber-100 text-amber-800 text-xs rounded-full">${tag}</span>
                    `).join('')}
                </div>
                <button class="w-full bg-amber-600 text-white py-2 px-4 rounded-lg hover:bg-amber-700 transition-colors font-medium"
                        onclick="menuManager.addToFavorites(${item.id})">
                    <i class="fas fa-heart mr-2"></i>Add to Favorites
                </button>
            </div>
        `;

        return itemDiv;
    }

    animateMenuItems() {
        const items = document.querySelectorAll('.menu-item');
        items.forEach((item, index) => {
            item.style.opacity = '0';
            item.style.transform = 'translateY(20px)';
            
            setTimeout(() => {
                item.style.opacity = '1';
                item.style.transform = 'translateY(0)';
                item.style.transition = 'opacity 0.5s ease, transform 0.5s ease';
            }, index * 100);
        });
    }

    searchItems(query) {
        const filteredItems = this.menuItems.filter(item => 
            item.active && 
            (item.name.toLowerCase().includes(query.toLowerCase()) ||
             item.description.toLowerCase().includes(query.toLowerCase()) ||
             item.tags.some(tag => tag.toLowerCase().includes(query.toLowerCase())))
        );

        this.displayFilteredItems(filteredItems);
    }

    displayFilteredItems(items) {
        const menuContainer = document.getElementById('menu-items');
        menuContainer.innerHTML = '';

        items.forEach(item => {
            const itemElement = this.createMenuItemElement(item);
            menuContainer.appendChild(itemElement);
        });

        this.animateMenuItems();
    }

    addToFavorites(itemId) {
        const item = this.menuItems.find(item => item.id === itemId);
        if (item) {
            // Get existing favorites from localStorage
            const favorites = window.app.getFromLocalStorage('favorites') || [];
            
            // Check if item is already in favorites
            const existingIndex = favorites.findIndex(fav => fav.id === itemId);
            
            if (existingIndex === -1) {
                // Add to favorites
                favorites.push(item);
                window.app.saveToLocalStorage('favorites', favorites);
                window.app.showNotification(`${item.name} added to favorites!`, 'success');
            } else {
                // Remove from favorites
                favorites.splice(existingIndex, 1);
                window.app.saveToLocalStorage('favorites', favorites);
                window.app.showNotification(`${item.name} removed from favorites!`, 'info');
            }
        }
    }

    getFavorites() {
        return window.app.getFromLocalStorage('favorites') || [];
    }

    getItemsByCategory(category) {
        return this.menuItems.filter(item => item.active && item.category === category);
    }

    getPopularItems() {
        return this.menuItems.filter(item => item.active && item.tags.includes('popular'));
    }
}

// Initialize menu manager when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    window.menuManager = new MenuManager();
});
