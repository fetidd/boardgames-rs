// Board Game Collection - Interactive Features

document.addEventListener('DOMContentLoaded', () => {
    // Form validation for add/edit game forms
    const gameForms = document.querySelectorAll('.game-form');
    gameForms.forEach(form => {
        form.addEventListener('submit', (e) => {
            const minPlayers = parseInt(form.querySelector('[name="min_players"]')?.value);
            const maxPlayers = parseInt(form.querySelector('[name="max_players"]')?.value);

            if (minPlayers && maxPlayers && minPlayers > maxPlayers) {
                e.preventDefault();
                alert('Minimum players cannot be greater than maximum players');
                return false;
            }

            // Validate ratings
            const fields = ['complexity', 'scraped_rating', 'user_rating'];
            for (const field of fields) {
                const input = form.querySelector(`[name="${field}"]`);
                if (input && input.value) {
                    const value = parseFloat(input.value);
                    if (value < 0 || value > 5) {
                        e.preventDefault();
                        alert(`${field.replace('_', ' ')} must be between 0 and 5`);
                        return false;
                    }
                }
            }
        });
    });

    // Auto-fill max players when min players is entered
    const minPlayersInput = document.querySelector('[name="min_players"]');
    const maxPlayersInput = document.querySelector('[name="max_players"]');

    if (minPlayersInput && maxPlayersInput) {
        minPlayersInput.addEventListener('change', () => {
            if (!maxPlayersInput.value && minPlayersInput.value) {
                maxPlayersInput.value = minPlayersInput.value;
            }
        });
    }

    // Suggester form validation
    const suggesterForm = document.querySelector('.suggester-form');
    if (suggesterForm) {
        suggesterForm.addEventListener('submit', (e) => {
            const minDuration = parseInt(suggesterForm.querySelector('[name="min_duration"]')?.value);
            const maxDuration = parseInt(suggesterForm.querySelector('[name="max_duration"]')?.value);

            if (minDuration && maxDuration && minDuration > maxDuration) {
                e.preventDefault();
                alert('Minimum duration cannot be greater than maximum duration');
                return false;
            }
        });
    }

    // Add loading state to buttons
    const forms = document.querySelectorAll('form');
    forms.forEach(form => {
        form.addEventListener('submit', function() {
            const submitBtn = this.querySelector('button[type="submit"]');
            if (submitBtn) {
                submitBtn.disabled = true;
                submitBtn.textContent = 'Loading...';
            }
        });
    });

    // Smooth scroll for navigation
    document.querySelectorAll('a[href^="#"]').forEach(anchor => {
        anchor.addEventListener('click', function (e) {
            e.preventDefault();
            const target = document.querySelector(this.getAttribute('href'));
            if (target) {
                target.scrollIntoView({ behavior: 'smooth' });
            }
        });
    });

    // Add fade-in animation to cards
    const observerOptions = {
        threshold: 0.1,
        rootMargin: '0px 0px -50px 0px'
    };

    const observer = new IntersectionObserver((entries) => {
        entries.forEach(entry => {
            if (entry.isIntersecting) {
                entry.target.style.opacity = '0';
                entry.target.style.transform = 'translateY(20px)';
                entry.target.style.transition = 'opacity 0.5s, transform 0.5s';

                setTimeout(() => {
                    entry.target.style.opacity = '1';
                    entry.target.style.transform = 'translateY(0)';
                }, 100);

                observer.unobserve(entry.target);
            }
        });
    }, observerOptions);

    document.querySelectorAll('.game-card, .feature-card').forEach(card => {
        observer.observe(card);
    });

    // Live search filter (client-side for browse page)
    const searchInput = document.querySelector('#live-search');
    if (searchInput) {
        let searchTimeout;
        searchInput.addEventListener('input', (e) => {
            clearTimeout(searchTimeout);
            searchTimeout = setTimeout(() => {
                const query = e.target.value.toLowerCase();
                const gameCards = document.querySelectorAll('.game-card');

                gameCards.forEach(card => {
                    const title = card.querySelector('h3').textContent.toLowerCase();
                    const description = card.querySelector('.game-description')?.textContent.toLowerCase() || '';

                    if (title.includes(query) || description.includes(query)) {
                        card.style.display = '';
                    } else {
                        card.style.display = 'none';
                    }
                });
            }, 300);
        });
    }

    // Rating stars interactive display
    const ratingInputs = document.querySelectorAll('input[name*="rating"], input[name="complexity"]');
    ratingInputs.forEach(input => {
        const container = document.createElement('div');
        container.className = 'rating-display';
        container.style.marginTop = '0.5rem';
        input.parentNode.appendChild(container);

        const updateStars = () => {
            const value = parseFloat(input.value) || 0;
            const fullStars = Math.floor(value);
            const hasHalf = value % 1 >= 0.5;
            let starsHTML = '';

            for (let i = 0; i < 5; i++) {
                if (i < fullStars) {
                    starsHTML += '★';
                } else if (i === fullStars && hasHalf) {
                    starsHTML += '⯨';
                } else {
                    starsHTML += '☆';
                }
            }

            container.innerHTML = `<span style="color: #f59e0b; font-size: 1.5rem;">${starsHTML}</span>`;
        };

        input.addEventListener('input', updateStars);
        updateStars();
    });

    // Quick stats display
    const gamesGrid = document.querySelector('.games-grid');
    if (gamesGrid && window.location.pathname === '/browse') {
        const gameCards = gamesGrid.querySelectorAll('.game-card');
        if (gameCards.length > 0) {
            const statsDiv = document.createElement('div');
            statsDiv.className = 'collection-stats';
            statsDiv.style.cssText = 'background: var(--surface); padding: 1.5rem; border-radius: 0.5rem; margin-bottom: 2rem; box-shadow: 0 1px 3px var(--shadow);';
            statsDiv.innerHTML = `
                <h3 style="margin-bottom: 1rem; color: var(--primary-color);">Collection Stats</h3>
                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 1rem;">
                    <div>
                        <strong>Total Games:</strong> ${gameCards.length}
                    </div>
                </div>
            `;
            gamesGrid.parentNode.insertBefore(statsDiv, gamesGrid);
        }
    }
});

// Utility function to format duration
function formatDuration(minutes) {
    if (minutes < 60) {
        return `${minutes} min`;
    }
    const hours = Math.floor(minutes / 60);
    const mins = minutes % 60;
    return mins > 0 ? `${hours}h ${mins}min` : `${hours}h`;
}

// Export collection as JSON
function exportCollection() {
    fetch('/api/games')
        .then(response => response.json())
        .then(data => {
            const dataStr = JSON.stringify(data, null, 2);
            const dataBlob = new Blob([dataStr], { type: 'application/json' });
            const url = URL.createObjectURL(dataBlob);
            const link = document.createElement('a');
            link.href = url;
            link.download = 'boardgames-collection.json';
            link.click();
            URL.revokeObjectURL(url);
        })
        .catch(error => console.error('Error exporting collection:', error));
}
